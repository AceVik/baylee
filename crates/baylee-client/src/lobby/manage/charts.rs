//! The gateway in numbers: what it holds, and what its machine, its process
//! and its database did in the last hour.

use super::Page;
use super::rows::{Texts, say_in, stacked};
use crate::hud::{glyph, tf, tf_bold};
use crate::lobby::parts;
use crate::shellkit::controls::Kit;
use crate::shellkit::{px_fixed, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::{Column, say};
use bevy::prelude::*;

/// How many bars an hour has: one for each minute.
const BARS: usize = 60;
/// The hour's samples where a gateway does not say: one every 5 seconds.
const HOUR: usize = 720;

/// A number the page keeps up to date.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cell {
    Online,
    Where,
    Running,
    Waiting,
    Today,
    Accounts,
    NewAccounts,
    Guests,
    Uptime,
    Version,
    Now(Column),
    Of(Column),
    Disk,
    Network,
    Connections,
    DatabaseSize,
    Requests,
    Messages,
    HostGames(usize),
    HostCpu(usize),
    HostMemory(usize),
}

/// One bar of a chart.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Bar {
    column: Column,
    nth: usize,
}

/// What a cell says now.
pub(super) fn words(lang: Lang, page: &Page, cell: Cell) -> String {
    let stats = page.overview.as_ref().map(|overview| &overview.stats);
    let sample = page.sample.as_ref();
    let count = |n: Option<u64>| n.map_or_else(|| "—".to_owned(), |n| lang.grouped(n));
    let some = |n: u64| lang.grouped(n);
    let of = |part: Option<u64>, total: Option<u64>| match (part, total) {
        (Some(part), Some(total)) => {
            Phrase::ManageOfTotal.fill(lang, &[&say::bytes(lang, part), &say::bytes(lang, total)])
        }
        (part, _) => say::or_unknown(lang, part, say::bytes),
    };
    let host = |n: usize| page.live.as_ref().and_then(|live| live.agents.get(n));
    match cell {
        Cell::Online => count(stats.map(|s| s.online.players)),
        Cell::Where => stats.map_or_else(String::new, |s| {
            format!(
                "{} · {}",
                Phrase::ManageInLobby.fill(lang, &[&some(s.online.in_lobby)]),
                Phrase::ManageAtTables.fill(lang, &[&some(s.online.seated)]),
            )
        }),
        Cell::Running => count(stats.map(|s| s.games.running)),
        Cell::Waiting => count(stats.map(|s| s.games.waiting)),
        Cell::Today => count(stats.map(|s| s.games.started.today_utc)),
        Cell::Accounts => count(stats.map(|s| s.accounts.registered)),
        Cell::NewAccounts => stats.map_or_else(String::new, |s| {
            Phrase::ManageNewToday.fill(lang, &[&some(s.accounts.created.today_utc)])
        }),
        Cell::Guests => count(stats.map(|s| s.guests.live)),
        Cell::Uptime => stats.map_or_else(
            || "—".to_owned(),
            |s| say::duration(lang, s.gateway.uptime_secs),
        ),
        Cell::Version => stats.map_or_else(|| "—".to_owned(), |s| s.gateway.build.version.clone()),
        Cell::Now(column) => sample.map_or_else(
            || Phrase::ManageUnknown.text(lang).to_owned(),
            |sample| match column {
                Column::Cpu => say::or_unknown(lang, sample.cpu, say::percent),
                Column::Memory => say::or_unknown(lang, sample.mem_used, say::bytes),
                Column::GatewayCpu => say::or_unknown(lang, sample.gateway_cpu, say::percent),
                Column::GatewayMemory => say::or_unknown(lang, sample.gateway_rss, say::bytes),
                Column::Database => say::or_unknown(lang, sample.db_ms, say::millis),
                Column::Answer => say::or_unknown(lang, sample.answer_ms, say::millis),
            },
        ),
        Cell::Of(Column::Cpu) => Phrase::ManageCores.fill(lang, &[&some(u64::from(page.cores))]),
        Cell::Of(Column::Memory) => page.host.mem_total.map_or_else(String::new, |total| {
            format!("/ {}", say::bytes(lang, total))
        }),
        Cell::Of(_) => Phrase::ManageLastHour.text(lang).to_owned(),
        Cell::Disk => of(sample.and_then(|s| s.disk_used), page.host.disk_total),
        Cell::Network => match sample.map(|s| (s.net_in, s.net_out)) {
            Some((Some(down), Some(up))) => format!(
                "↓ {}  ↑ {}",
                say::byte_rate(lang, down),
                say::byte_rate(lang, up)
            ),
            _ => Phrase::ManageUnknown.text(lang).to_owned(),
        },
        Cell::Connections => say::or_unknown(lang, sample.and_then(|s| s.sockets), |lang, n| {
            lang.grouped(u64::from(n))
        }),
        Cell::DatabaseSize => say::or_unknown(lang, page.host.db_size, say::bytes),
        Cell::Requests => say::or_unknown(lang, sample.map(|s| s.requests), say::per_second),
        Cell::Messages => say::or_unknown(lang, sample.map(|s| s.frames), say::per_second),
        Cell::HostGames(n) => host(n).map_or_else(String::new, |agent| {
            let of = Phrase::ManageOfTotal.fill(
                lang,
                &[
                    &some(u64::from(agent.games)),
                    &some(u64::from(agent.capacity)),
                ],
            );
            Phrase::ManageGamesCount.fill(lang, &[&of])
        }),
        Cell::HostCpu(n) => say::or_unknown(lang, host(n).and_then(|a| a.cpu), say::percent),
        Cell::HostMemory(n) => {
            let agent = host(n);
            of(
                agent.and_then(|a| a.mem_used),
                agent.and_then(|a| a.mem_total),
            )
        }
    }
}

/// The top of a column's chart: a machine's shares are of the whole, the
/// others of the most the hour saw.
fn top(page: &Page, column: Column) -> f64 {
    #[allow(clippy::cast_precision_loss)] // a chart's height
    match column {
        Column::Cpu => 1.0,
        Column::Memory => page.host.mem_total.unwrap_or(0) as f64,
        _ => page.history.most(column),
    }
}

fn heights(page: &Page, column: Column) -> Vec<Option<f32>> {
    let keep = if page.keep == 0 { HOUR } else { page.keep };
    page.history.bars(column, BARS, keep, top(page, column))
}

/// A bar's height: something measured is never quite invisible.
fn height(share: Option<f32>) -> Val {
    share.map_or(Val::Px(0.0), |share| percent((share * 100.0).max(3.0)))
}

/// Says every number again and moves every bar, where they stand.
pub(super) fn renew(
    lang: Lang,
    page: &Page,
    cells: &Query<(Entity, &Cell)>,
    texts: &mut Texts,
    bars: &mut Query<(&Bar, &mut Node)>,
) {
    for (at, cell) in cells {
        say_in(texts, at, words(lang, page, *cell));
    }
    let mut drawn: Vec<(Column, Vec<Option<f32>>)> = Vec::new();
    for (bar, mut node) in bars.iter_mut() {
        if !drawn.iter().any(|(column, _)| *column == bar.column) {
            drawn.push((bar.column, heights(page, bar.column)));
        }
        let share = drawn
            .iter()
            .find(|(column, _)| *column == bar.column)
            .and_then(|(_, shares)| shares.get(bar.nth).copied().flatten());
        let tall = height(share);
        if node.height != tall {
            node.height = tall;
        }
    }
}

fn cell(
    commands: &mut Commands,
    page: &Page,
    kit: Kit,
    what: Cell,
    font: TextFont,
    ink: Color,
) -> Entity {
    commands
        .spawn((
            what,
            Text::new(words(kit.lang(), page, what)),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::NoWrap),
            font,
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

/// The gap between cards, and between what belongs together.
const GAP: f32 = 12.0;

/// Things side by side, as many as `across` where the window has the room.
fn grid(commands: &mut Commands, kit: Kit, across: u16, gap: f32, cards: &[Entity]) -> Entity {
    let across = if stacked(kit) { across.min(2) } else { across };
    commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                grid_template_columns: RepeatedGridTrack::flex(across, 1.0),
                column_gap: kit.m.px(gap),
                row_gap: kit.m.px(GAP),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(cards)
        .id()
}

fn card(commands: &mut Commands, kit: Kit, children: &[Entity]) -> Entity {
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(4.0),
                padding: UiRect::all(kit.m.px(12.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip_x(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.55)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .add_children(children)
        .id()
}

/// A glyph and what the card is about.
fn caption(commands: &mut Commands, kit: Kit, mark: char, phrase: Phrase) -> Entity {
    parts::marked_line(
        commands,
        kit,
        mark,
        phrase.text(kit.lang()),
        kit.m.small,
        tokens::MUTED,
    )
}

/// A number with what it counts over it and a word more under it.
fn figure(
    commands: &mut Commands,
    kit: Kit,
    page: &Page,
    (mark, phrase): (char, Phrase),
    number: Cell,
    more: Option<Cell>,
) -> Entity {
    let head = caption(commands, kit, mark, phrase);
    let size = tf_bold(kit.fonts, kit.m.head);
    let value = cell(commands, page, kit, number, size, tokens::INK);
    let small = tf(kit.fonts, kit.m.small);
    let under = match more {
        Some(more) => cell(commands, page, kit, more, small, tokens::MUTED),
        // The line is there all the same, so the numbers stand on one level.
        None => commands
            .spawn((Text::new(" "), small, Pickable::IGNORE))
            .id(),
    };
    card(commands, kit, &[head, value, under])
}

/// The hour of a measurement, with what it is now.
fn chart(
    commands: &mut Commands,
    kit: Kit,
    page: &Page,
    (mark, phrase): (char, Phrase),
    column: Column,
) -> Entity {
    let head = caption(commands, kit, mark, phrase);
    let big = tf_bold(kit.fonts, kit.m.head);
    let value = cell(commands, page, kit, Cell::Now(column), big, tokens::INK);
    let small = tf(kit.fonts, kit.m.small);
    let of = cell(commands, page, kit, Cell::Of(column), small, tokens::MUTED);
    let now = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Baseline,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[value, of])
        .id();
    let plot = commands
        .spawn((
            Node {
                width: percent(100),
                height: kit.m.px(44.0),
                align_items: AlignItems::FlexEnd,
                column_gap: px_fixed(1.0),
                border: UiRect::bottom(px_fixed(1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    let bars: Vec<Entity> = heights(page, column)
        .into_iter()
        .enumerate()
        .map(|(nth, share)| {
            commands
                .spawn((
                    Bar { column, nth },
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px_fixed(0.0),
                        height: height(share),
                        border_radius: BorderRadius::top(px_fixed(1.5)),
                        ..default()
                    },
                    BackgroundColor(tokens::ACCENT.with_alpha(0.75)),
                    Pickable::IGNORE,
                ))
                .id()
        })
        .collect();
    commands.entity(plot).add_children(&bars);
    card(commands, kit, &[head, now, plot])
}

/// A group's name.
fn heading(commands: &mut Commands, kit: Kit, phrase: Phrase) -> Entity {
    commands
        .spawn((
            Text::new(phrase.text(kit.lang())),
            tf_bold(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Node {
                margin: UiRect::top(kit.m.px(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A line of a list of facts: what, and how much.
fn fact(commands: &mut Commands, kit: Kit, page: &Page, name: &str, values: &[Cell]) -> Entity {
    let text = tf(kit.fonts, kit.m.text);
    let what = commands
        .spawn((
            Text::new(name),
            text.clone(),
            TextColor(tokens::MUTED),
            Node {
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                min_height: kit.m.px(30.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(16.0),
                border: UiRect::bottom(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(tokens::BORDER.with_alpha(0.35)),
            Pickable::IGNORE,
        ))
        .add_child(what)
        .id();
    for value in values {
        let said = cell(commands, page, kit, *value, text.clone(), tokens::INK);
        commands.entity(row).add_child(said);
    }
    row
}

fn column(commands: &mut Commands, kit: Kit, gap: f32, children: &[Entity]) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(gap),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(children)
        .id()
}

/// "Overview": what the gateway holds, and how it does.
pub(super) fn overview(commands: &mut Commands, at: Entity, kit: Kit, page: &Page) {
    let figures = [
        (
            glyph::FRIENDS,
            Phrase::GatewayOnlinePlayers,
            Cell::Online,
            Some(Cell::Where),
        ),
        (
            glyph::PLAY,
            Phrase::GatewayRunningLabel,
            Cell::Running,
            None,
        ),
        (
            glyph::CHAIR,
            Phrase::GatewayWaitingLabel,
            Cell::Waiting,
            None,
        ),
        (glyph::CALENDAR, Phrase::ManageGamesToday, Cell::Today, None),
        (
            glyph::PERSON,
            Phrase::ManageAccounts,
            Cell::Accounts,
            Some(Cell::NewAccounts),
        ),
        (glyph::TAG, Phrase::ManageGuests, Cell::Guests, None),
        (glyph::CLOCK, Phrase::ManageUptime, Cell::Uptime, None),
        (
            glyph::INFO,
            Phrase::GatewayServerVersion,
            Cell::Version,
            None,
        ),
    ]
    .map(|(mark, phrase, number, more)| figure(commands, kit, page, (mark, phrase), number, more));
    let figures = grid(commands, kit, 4, GAP, &figures);
    let charts = [
        chart(
            commands,
            kit,
            page,
            (glyph::CHARGE, Phrase::ManageCpu),
            Column::Cpu,
        ),
        chart(
            commands,
            kit,
            page,
            (glyph::STOPWATCH, Phrase::ManageAnswer),
            Column::Answer,
        ),
    ];
    let charts = grid(commands, kit, 2, GAP, &charts);
    let all = column(commands, kit, GAP, &[figures, charts]);
    commands.entity(at).add_child(all);
}

/// "Server": the machine, the gateway's own process, and the engine hosts.
pub(super) fn server(commands: &mut Commands, at: Entity, kit: Kit, page: &Page) {
    let lang = kit.lang();
    let half = |commands: &mut Commands,
                phrase: Phrase,
                charts: [((char, Phrase), Column); 2],
                facts: [(Phrase, Cell); 4]| {
        let head = heading(commands, kit, phrase);
        let charts = charts.map(|(what, column)| chart(commands, kit, page, what, column));
        let charts = grid(commands, kit, 2, GAP, &charts);
        let facts =
            facts.map(|(phrase, value)| fact(commands, kit, page, phrase.text(lang), &[value]));
        let facts = column(commands, kit, 6.0, &facts);
        column(commands, kit, 8.0, &[head, charts, facts])
    };
    let cpu = (glyph::CHARGE, Phrase::ManageCpu);
    let memory = (glyph::LAYERS, Phrase::ManageMemory);
    let machine = half(
        commands,
        Phrase::ManageMachine,
        [(cpu, Column::Cpu), (memory, Column::Memory)],
        [
            (Phrase::ManageDisk, Cell::Disk),
            (Phrase::ManageNetwork, Cell::Network),
            (Phrase::ManageConnections, Cell::Connections),
            (Phrase::ManageDatabaseSize, Cell::DatabaseSize),
        ],
    );
    let gateway = half(
        commands,
        Phrase::ManageGateway,
        [(cpu, Column::GatewayCpu), (memory, Column::GatewayMemory)],
        [
            (Phrase::ManageDatabase, Cell::Now(Column::Database)),
            (Phrase::ManageAnswer, Cell::Now(Column::Answer)),
            (Phrase::ManageRequests, Cell::Requests),
            (Phrase::ManageMessages, Cell::Messages),
        ],
    );
    let across = if stacked(kit) { 1 } else { 2 };
    // Two lists of facts side by side: more air between them than in them.
    let halves = grid(commands, kit, across, 2.0 * GAP, &[machine, gateway]);
    let mut all = vec![halves];
    let hosts = page.live.as_ref().map_or(&[][..], |live| &live.agents[..]);
    if !hosts.is_empty() {
        all.push(heading(commands, kit, Phrase::ManageHosts));
    }
    for (n, host) in hosts.iter().enumerate() {
        all.push(fact(
            commands,
            kit,
            page,
            &host.name,
            &[Cell::HostGames(n), Cell::HostCpu(n), Cell::HostMemory(n)],
        ));
    }
    let all = column(commands, kit, 8.0, &all);
    commands.entity(at).add_child(all);
}
