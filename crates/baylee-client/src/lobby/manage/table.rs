//! A table: its heads, by which it is sorted, its rows, and under them how
//! many there are, the way through them and the copy as text. A row that says
//! the same after a new answer stays as it stands.

use super::blocks::{self, Room};
use super::draw::{figures, ink, wide};
use super::{Action, stops};
use crate::hud::{glyph, tf};
use crate::lobby::thumbnails::spawn_sized;
use crate::lobby::{HoverCard, hover_of_index};
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::px_fixed;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::manage::desk::Act;
use baylee_client_core::manage::desk::sheet::{self, Cell, Column, Control, Row, Table, Tone};
use baylee_client_core::manage::desk::table::columns_shown;
use baylee_client_kit::elide::ElideText;
use baylee_client_kit::fonts::{UI_SCALE, icon_tf, tf_bold};
use bevy::prelude::*;

/// So many controls behind a row have places of their own for the keyboard.
pub(super) const BEHIND: usize = 6;

#[derive(Component)]
pub(super) struct Viewport;

#[derive(Component)]
pub(super) struct Pinned(Entity);

#[derive(Component)]
pub(super) struct WindowRow {
    row: Row,
    layout: Layout,
    names: stops::Names,
    n: usize,
    last: bool,
    metrics: crate::shellkit::ShellMetrics,
    lang: baylee_client_core::i18n::Lang,
}

/// Keep the measured height when the cells leave the viewport. The extra
/// row at either edge gives arrow navigation a focus target to scroll to.
pub(super) fn window(
    mut commands: Commands,
    fonts: Res<crate::hud::UiFonts>,
    viewport: Query<(&ComputedNode, &UiGlobalTransform), With<Viewport>>,
    bounds: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut rows: Query<(Entity, &WindowRow, Has<Children>, &mut Node)>,
    mut heads: Query<(Entity, &Pinned, &mut UiTransform, &mut BackgroundColor)>,
) {
    let Ok((view, origin)) = viewport.single() else {
        return;
    };
    let top = origin.translation.y - view.size().y * 0.5;
    let bottom = top + view.size().y;
    for (entity, row, mounted, mut node) in &mut rows {
        let Ok((size, at)) = bounds.get(entity) else {
            continue;
        };
        let h = size.size().y;
        if h <= 0.0 {
            continue;
        }
        let visible = at.translation.y + 1.5 * h > top && at.translation.y - 1.5 * h < bottom;
        if visible == mounted {
            continue;
        }
        if visible {
            let kit = Kit {
                fonts: &fonts,
                m: row.metrics,
                language: row.lang,
            };
            let content = draw_row(
                &mut commands,
                kit,
                &row.row,
                &row.layout,
                row.names,
                row.n,
                row.last,
            );
            commands.entity(entity).add_child(content);
            node.height = Val::Auto;
        } else {
            node.height = px_fixed(h * size.inverse_scale_factor());
            commands.entity(entity).despawn_children();
        }
    }
    for (entity, pin, mut transform, mut color) in &mut heads {
        let (Ok((size, at)), Ok((card, center))) = (bounds.get(entity), bounds.get(pin.0)) else {
            continue;
        };
        let inv = size.inverse_scale_factor();
        let old = if let Val::Px(px) = transform.translation.y {
            px
        } else {
            0.0
        };
        let until = center.translation.y + card.size().y * 0.5 - size.size().y;
        let offset =
            ((top.min(until) - at.translation.y + size.size().y * 0.5) * inv + old).max(0.0);
        transform.set_if_neq(UiTransform::from_translation(Val2::px(0.0, offset)));
        color.set_if_neq(BackgroundColor(if offset > 0.0 {
            crate::shellkit::tokens::PANEL
        } else {
            Color::NONE
        }));
    }
}

/// A column that has room.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    /// Which of the table's.
    at: usize,
    wide: f32,
    /// Its words stand to the right.
    number: bool,
    /// Room before its words.
    apart: f32,
}

/// How wide each column stands, those that found no room left out.
#[derive(Clone, Debug, PartialEq)]
struct Layout {
    columns: Vec<Place>,
    /// In a short window the subject and its companion share one column.
    second: Option<usize>,
    gap: f32,
    /// The buttons behind every row.
    behind: f32,
    /// No row has more than one: they are drawn as wide as each other.
    single: bool,
    /// The sign that a row opens something.
    opens: f32,
}

/// A row that stands.
struct Stands {
    row: Row,
    /// Nothing stands under it.
    last: bool,
    entity: Entity,
}

/// A table that stands, and what it was drawn from.
pub(super) struct Drawn {
    entity: Entity,
    list: Entity,
    foot: Entity,
    at: usize,
    /// Without its rows, which are kept apart.
    table: Table,
    layout: Layout,
    rows: Vec<Stands>,
}

/// The size of a cell's words.
fn size(kit: Kit) -> f32 {
    kit.m.small * 1.08
}

/// How wide the buttons behind `row` are.
fn behind(kit: Kit, row: &Row) -> f32 {
    row.presses
        .iter()
        .map(|press| match press {
            // As wide as it is high.
            Control::Press { sign: Some(_), .. } => kit.m.scaled(33.0).max(kit.m.hit),
            Control::Press { text, weight, .. } => {
                let apart = if *weight == sheet::Weight::Danger {
                    kit.m.scaled(10.0)
                } else {
                    0.0
                };
                let sign = kit.m.small * 0.9 + kit.m.scaled(6.0);
                wide(text, kit.m.small) * 1.04 + kit.m.scaled(28.0) + sign + apart
            }
            _ => 0.0,
        })
        .sum()
}

/// To whole steps, so that a digit more moves no column.
fn step(kit: Kit, width: f32) -> f32 {
    let step = kit.m.scaled(8.0);
    (width / step).ceil() * step
}

/// How far a column's words stand from the number before them, whose last
/// digit is close to them.
fn apart(kit: Kit, table: &Table, at: usize) -> f32 {
    let behind = at
        .checked_sub(1)
        .is_some_and(|before| table.columns[before].number && !table.columns[at].number);
    if behind { kit.m.scaled(18.0) } else { 0.0 }
}

#[expect(
    clippy::too_many_lines,
    reason = "one row of widths, shared out in turn"
)]
fn lay_out(room: Room, table: &Table) -> Layout {
    let kit = room.kit;
    let letter = size(kit) * UI_SCALE * 0.52;
    let gap = kit.m.scaled(14.0);
    let caret = kit.m.small * 1.3;
    let inner = room.wide - blocks::rim(kit);
    let kept = table
        .rows
        .iter()
        .map(|row| behind(kit, row))
        .fold(0.0_f32, f32::max);
    let kept = step(kit, kept);
    let opens = if table.rows.iter().any(|row| row.opens.is_some()) {
        kit.m.scaled(10.0) + gap
    } else {
        0.0
    };
    let widest = |at: usize| {
        table
            .rows
            .iter()
            .filter_map(|row| row.cells.get(at))
            .map(|cell| {
                let caption = cell
                    .caption
                    .as_deref()
                    .map_or(0.0, |s| wide(s, kit.m.small));
                wide(&cell.text, size(kit)).max(caption)
            })
            .fold(0.0_f32, f32::max)
    };
    // What each needs, and what it would have.
    let mut needs: Vec<(f32, f32)> = table
        .columns
        .iter()
        .enumerate()
        .map(|(at, column)| {
            let head = (wide(&column.name, kit.m.small) + caret).max(if kit.m.touch() {
                kit.m.hit
            } else {
                0.0
            });
            // Words behind a number stand off from it.
            let apart = apart(kit, table, at);
            let cells = widest(at) * 1.03;
            if column.least.is_infinite() {
                // Only for the copy: there is never room for it.
                (f32::INFINITY, f32::INFINITY)
            } else if column.number {
                let needs = step(kit, head.max(cells));
                (needs, needs)
            } else {
                let least = head.max((column.least * letter).min(cells.max(head)));
                let least = step(kit, least);
                (least + apart, step(kit, cells).max(least) + apart)
            }
        })
        .collect();
    let columns: Vec<Column> = table
        .columns
        .iter()
        .zip(&needs)
        .map(|(column, (least, _))| Column {
            least: least / letter,
            ..column.clone()
        })
        .collect();
    let shown = columns_shown(&columns, inner, letter, gap, kept + opens);
    let mut standing: Vec<usize> = (0..columns.len()).filter(|at| shown[*at]).collect();
    let second = summaries(kit, table, &mut standing);
    if let Some(other) = second {
        let subject = table.about;
        // Both headings still sort. Give the pair enough room for both and
        // let the longer of the two lines determine its share of extra space.
        let heading = |at: usize| (wide(&columns[at].name, kit.m.small) + caret).max(kit.m.hit);
        let least = (heading(subject) + gap + heading(other)).max(needs[subject].0);
        needs[subject] = (least, least.max(needs[subject].1).max(needs[other].1));
    }
    let gaps = gap * standing.len().saturating_sub(1) as f32;
    let mut left = inner - kept - opens - gaps - if kept > 0.0 { gap } else { 0.0 };
    let mut widths: Vec<f32> = standing.iter().map(|at| needs[*at].0).collect();
    left -= widths.iter().sum::<f32>();
    if left < 0.0 {
        // Words give way, and are shortened: a number is not.
        let words: f32 = standing
            .iter()
            .zip(&widths)
            .filter(|(at, _)| !columns[**at].number)
            .map(|(_, width)| width)
            .sum();
        let part = ((words + left) / words.max(1.0)).clamp(0.2, 1.0);
        for (width, at) in widths.iter_mut().zip(&standing) {
            if !columns[*at].number {
                *width *= part;
            }
        }
    } else {
        // First what words need to be whole, then to each its part.
        // the ones that lack little before the one that lacks much.
        let mut short: Vec<(usize, f32)> = standing
            .iter()
            .enumerate()
            .map(|(n, at)| (n, needs[*at].1 - needs[*at].0))
            .collect();
        short.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (done, (n, lacks)) in short.iter().enumerate() {
            let more = lacks.min(left / (short.len() - done) as f32);
            widths[*n] += more;
            left -= more;
        }
        let grows = |at: &usize| {
            if second.is_some() && *at == table.about {
                columns[*at].grow.max(4.0)
            } else if columns[*at].number {
                0.5
            } else {
                columns[*at].grow.max(0.1)
            }
        };
        let all: f32 = standing.iter().map(grows).sum();
        for (width, at) in widths.iter_mut().zip(&standing) {
            *width += left.max(0.0) * grows(at) / all.max(0.1);
        }
    }
    Layout {
        second,
        columns: standing
            .into_iter()
            .zip(widths)
            .map(|(at, wide)| Place {
                at,
                wide: wide.floor(),
                number: columns[at].number,
                apart: apart(kit, table, at),
            })
            .collect(),
        gap,
        behind: kept,
        single: table.rows.iter().all(|row| row.presses.len() <= 1),
        opens,
    }
}

/// Keep the row's subject and its most descriptive text together, with the
/// most important figures alongside. Only omit cells when the row opens.
fn summaries(kit: Kit, table: &Table, shown: &mut Vec<usize>) -> Option<usize> {
    if !kit.m.on_a_phones_glass()
        || table.of_chart
        || shown.len() < 2
        || !table
            .rows
            .iter()
            .all(|row| matches!(row.opens, Some(Act::Open(_))))
    {
        return None;
    }
    let subject = table.about;
    let other = table
        .columns
        .iter()
        .enumerate()
        .filter(|(at, column)| *at != subject && !column.number)
        .min_by(|(_, a), (_, b)| a.spare.cmp(&b.spare).then(b.grow.total_cmp(&a.grow)))
        .map(|(at, _)| at)?;
    shown.retain(|at| *at != subject && *at != other);
    shown.sort_by_key(|at| table.columns[*at].spare);
    shown.truncate(3);
    shown.insert(0, subject);
    Some(other)
}

impl Drawn {
    pub(super) fn entity(&self) -> Entity {
        self.entity
    }

    pub(super) fn new(commands: &mut Commands, room: Room, table: &Table, at: usize) -> Self {
        let kit = room.kit;
        let layout = lay_out(room, table);
        let names = stops::part(at);
        let entity = blocks::card(commands, kit);
        if headed(table) {
            let mut others = Vec::new();
            if table.of_chart {
                others.push((Act::AsTable(table.id), Phrase::ManageAsChart, '\u{f080}'));
            }
            if !table.rows.is_empty() {
                others.push((Act::Copy(table.id), Phrase::CopyAsText, glyph::COPY));
            }
            let top = top(
                commands,
                room,
                table.title.as_deref(),
                table.note.as_deref(),
                others,
                names,
            );
            commands.entity(entity).add_child(top);
        }
        if !table.rows.is_empty() {
            let heads = heads(commands, kit, table, &layout, names);
            commands.entity(heads).insert((
                Pinned(entity),
                ZIndex(2),
                BackgroundColor(Color::NONE),
            ));
            commands.entity(entity).add_child(heads);
        }
        let list = commands
            .spawn((
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let foot = commands
            .spawn((
                Node {
                    width: percent(100),
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(10.0),
                    row_gap: px_fixed(0.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(entity).add_children(&[list, foot]);
        let mut drawn = Self {
            entity,
            list,
            foot,
            at,
            table: bare(table),
            layout,
            rows: Vec::new(),
        };
        drawn.fill(commands, room, table);
        drawn.under(commands, room, table);
        drawn
    }

    /// Changes what stands to what `table` says. `false` where it is another
    /// table by now, or has other columns.
    pub(super) fn renew(
        &mut self,
        commands: &mut Commands,
        room: Room,
        table: &Table,
        at: usize,
    ) -> bool {
        let now = bare(table);
        let was = &self.table;
        let stands = self.at == at
            && was.id == now.id
            && was.title == now.title
            && was.note == now.note
            && was.columns == now.columns
            && was.sorted == now.sorted
            && was.of_chart == now.of_chart
            && self.rows.is_empty() == table.rows.is_empty()
            && !table.rows.is_empty()
            && self.layout == lay_out(room, table);
        if !stands {
            return false;
        }
        self.fill(commands, room, table);
        if self.table != now {
            commands.entity(self.foot).despawn_children();
            self.under(commands, room, table);
            self.table = now;
        }
        true
    }

    fn fill(&mut self, commands: &mut Commands, room: Room, table: &Table) {
        let names = stops::part(self.at);
        for (n, row) in table.rows.iter().enumerate() {
            let last = n + 1 == table.rows.len();
            if let Some(stands) = self.rows.get(n)
                && stands.row == *row
                && stands.last == last
            {
                continue;
            }
            let content = draw_row(commands, room.kit, row, &self.layout, names, n, last);
            let entity = commands
                .spawn((
                    Node {
                        width: percent(100),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                    WindowRow {
                        row: row.clone(),
                        layout: self.layout.clone(),
                        names,
                        n,
                        last,
                        metrics: room.kit.m,
                        lang: room.lang,
                    },
                ))
                .add_child(content)
                .id();
            let stands = Stands {
                row: row.clone(),
                last,
                entity,
            };
            if let Some(was) = self.rows.get_mut(n) {
                commands.entity(was.entity).try_despawn();
                commands.entity(self.list).insert_children(n, &[entity]);
                *was = stands;
            } else {
                commands.entity(self.list).add_child(entity);
                self.rows.push(stands);
            }
        }
        for gone in self.rows.drain(table.rows.len().min(self.rows.len())..) {
            commands.entity(gone.entity).try_despawn();
        }
        if table.rows.is_empty() {
            let text = if table.hidden {
                Phrase::SettingsNoMatch.text(room.lang)
            } else {
                table
                    .empty
                    .as_deref()
                    .unwrap_or_else(|| Phrase::ManageNothingYet.text(room.lang))
            };
            let line = blocks::note(commands, room.kit, text, Tone::Quiet);
            commands
                .entity(self.list)
                .despawn_children()
                .add_child(line);
        }
    }

    /// What stands under the rows.
    fn under(&self, commands: &mut Commands, room: Room, table: &Table) {
        let kit = room.kit;
        let headed = headed(table);
        let turns = table.pages > 1 || table.more || !headed;
        let all = table.total.filter(|total| *total > table.found as u64);
        let display = if table.rows.is_empty() || !(turns || all.is_some()) {
            Display::None
        } else {
            Display::Flex
        };
        commands
            .entity(self.foot)
            .entry::<Node>()
            .and_modify(move |mut node| node.display = display);
        if display == Display::None {
            return;
        }
        let count = |n: usize| room.lang.grouped(n as u64);
        let of = all.map_or_else(|| count(table.found), |total| room.lang.grouped(total));
        let first = table.page * table.per_page + 1;
        let part = if table.pages > 1 {
            let last = first + table.rows.len() - 1;
            Some(format!("{}\u{2013}{}", count(first), count(last)))
        } else {
            all.map(|_| count(table.found))
        };
        if let Some(part) = part {
            let words = commands
                .spawn((
                    Text::new(Phrase::ManageOfTotal.fill(room.lang, &[&part, &of])),
                    figures(tf(kit.fonts, kit.m.small)),
                    TextColor(kit.look().muted),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(self.foot).add_child(words);
        }
        self.page_buttons(commands, room, table);
    }

    fn page_buttons(&self, commands: &mut Commands, room: Room, table: &Table) {
        let kit = room.kit;
        let name = stops::part(self.at).foot;
        if table.pages > 1 {
            let turn = |to: Option<usize>| {
                to.map(|to| Act::Page {
                    table: table.id,
                    to,
                })
            };
            let back = turn(table.page.checked_sub(1));
            let on = turn(Some(table.page + 1).filter(|to| *to < table.pages));
            for (n, (act, sign)) in [(back, '\u{f053}'), (on, '\u{f054}')]
                .into_iter()
                .enumerate()
            {
                let live = if act.is_some() {
                    Live::Yes
                } else {
                    Live::No("")
                };
                let does = act.map_or(Action::Nothing, Action::Do);
                let turn = controls::button_compact_squared(
                    commands,
                    kit,
                    Some(sign),
                    "",
                    Weight::Secondary,
                    live,
                    (does, stops::nth(name, n)),
                );
                let tip = if n == 0 {
                    Phrase::RankedPrevPage
                } else {
                    Phrase::RankedNextPage
                };
                controls::attach_tooltip(commands, turn, kit, tip.text(room.lang));
                commands.entity(turn).insert(controls::FocusTooltip);
                commands.entity(self.foot).add_child(turn);
            }
        }
        if table.more {
            let more = controls::button_compact_squared(
                commands,
                kit,
                Some(glyph::PLUS),
                Phrase::ManageLoadMore.text(room.lang),
                Weight::Secondary,
                Live::Yes,
                (Action::Do(Act::Further(table.id)), stops::nth(name, 2)),
            );
            commands.entity(self.foot).add_child(more);
        }
        if headed(table) {
            return;
        }
        let copy = controls::button_compact_squared(
            commands,
            kit,
            Some(glyph::COPY),
            Phrase::CopyAsText.text(room.lang),
            Weight::Ghost,
            Live::Yes,
            (Action::Do(Act::Copy(table.id)), stops::nth(name, 3)),
        );
        commands
            .entity(copy)
            .entry::<Node>()
            .and_modify(|mut node| node.margin.left = Val::Auto);
        commands.entity(self.foot).add_child(copy);
    }
}

/// Whether a line stands over `table`, with what one can do with all of it.
const fn headed(table: &Table) -> bool {
    table.title.is_some() || table.note.is_some() || table.of_chart
}

/// `table` without its rows.
fn bare(table: &Table) -> Table {
    Table {
        rows: Vec::new(),
        ..table.clone()
    }
}

/// The line over a table or a chart: what it is, what else is to be known, and
/// the way to the other form of it.
pub(super) fn top(
    commands: &mut Commands,
    room: Room,
    title: Option<&str>,
    note: Option<&str>,
    others: impl IntoIterator<Item = (Act, Phrase, char)>,
    names: stops::Names,
) -> Entity {
    let kit = room.kit;
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(1.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(title) = title {
        commands.entity(words).with_child((
            Text::new(title),
            tf_bold(kit.fonts, kit.m.text),
            TextColor(kit.look().ink),
            Pickable::IGNORE,
        ));
    }
    if let Some(note) = note {
        commands.entity(words).with_child((
            Text::new(note),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ));
    }
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::FlexStart,
                column_gap: kit.m.px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(words)
        .id();
    for (n, (act, phrase, sign)) in others.into_iter().enumerate() {
        let turn = controls::button_compact_squared(
            commands,
            kit,
            Some(sign),
            if kit.m.on_a_phones_glass() {
                ""
            } else {
                phrase.text(room.lang)
            },
            Weight::Ghost,
            Live::Yes,
            (Action::Do(act), stops::nth(names.head, n)),
        );
        // It is as high as a line, whatever a finger needs around it.
        if kit.m.on_a_phones_glass() {
            controls::attach_tooltip(commands, turn, kit, phrase.text(room.lang));
            commands.entity(turn).insert(controls::FocusTooltip);
        }
        let above = if kit.m.touch() {
            0.0
        } else {
            ((kit.m.scaled(26.0) - kit.m.hit) * 0.5).min(0.0)
        };
        commands
            .entity(turn)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.margin = UiRect::vertical(px_fixed(above));
                node.flex_shrink = 0.0;
            });
        commands.entity(row).add_child(turn);
    }
    row
}

/// The two stacked values share a width but keep separate sort buttons.
fn headings(kit: Kit, table: &Table, layout: &Layout) -> Vec<Place> {
    let mut heads = layout.columns.clone();
    if let Some(other) = layout.second {
        let first = &mut heads[0];
        let room = first.wide - layout.gap;
        if room >= kit.m.hit * 2.0 {
            let width = |at: usize| {
                (wide(&table.columns[at].name, kit.m.small) + kit.m.small * 1.3).max(kit.m.hit)
            };
            let share = width(first.at) / (width(first.at) + width(other));
            first.wide = (room * share).clamp(kit.m.hit, room - kit.m.hit);
            let wide = room - first.wide;
            heads.insert(
                1,
                Place {
                    at: other,
                    wide,
                    apart: 0.0,
                    number: false,
                },
            );
        }
    }
    heads
}

fn heads(
    commands: &mut Commands,
    kit: Kit,
    table: &Table,
    layout: &Layout,
    names: stops::Names,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                column_gap: px_fixed(layout.gap),
                border: UiRect::bottom(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(kit.look().border.with_alpha(0.5)),
            Pickable::IGNORE,
        ))
        .id();
    let height = if kit.m.touch() {
        kit.m.hit
    } else {
        kit.m.scaled(28.0)
    };
    for (n, place) in headings(kit, table, layout).iter().enumerate() {
        let column = &table.columns[place.at];
        let by = table.sorted.filter(|(by, _)| *by == place.at);
        let words = commands
            .spawn((
                Text::new(&column.name),
                if by.is_some() {
                    tf_bold(kit.fonts, kit.m.small)
                } else {
                    tf(kit.fonts, kit.m.small)
                },
                TextColor(if by.is_some() {
                    kit.look().ink
                } else {
                    kit.look().muted
                }),
                TextLayout::no_wrap(),
                ElideText::new(&column.name),
                Pickable::IGNORE,
            ))
            .id();
        let clip = commands
            .spawn((
                Node {
                    flex_shrink: 1.0,
                    min_width: px_fixed(0.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(words)
            .id();
        let mark = by.map(|(_, least)| {
            commands
                .spawn((
                    Text::new(if least { "\u{f0d8}" } else { "\u{f0d7}" }),
                    icon_tf(kit.fonts, kit.m.small * 0.95),
                    TextColor(kit.look().accent),
                    Pickable::IGNORE,
                ))
                .id()
        });
        let mut parts = vec![clip];
        // A number's head ends where the number does.
        parts.splice(if column.number { 0..0 } else { 1..1 }, mark);
        let head = commands
            .spawn((
                Action::Do(Act::Sort {
                    table: table.id,
                    column: place.at,
                    number: column.number,
                }),
                stops::nth(names.head, n + 2),
                Node {
                    width: px_fixed(place.wide),
                    padding: UiRect::left(px_fixed(place.apart)),
                    min_height: px_fixed(height),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(4.0),
                    justify_content: if column.number {
                        JustifyContent::FlexEnd
                    } else {
                        JustifyContent::FlexStart
                    },
                    border_radius: BorderRadius::all(px_fixed(4.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                baylee_client_kit::feel::Feel::tinting_to(Color::NONE, kit.look().hover),
            ))
            .add_children(&parts)
            .id();
        commands.entity(row).add_child(head);
    }
    row
}

fn draw_row(
    commands: &mut Commands,
    kit: Kit,
    row: &Row,
    layout: &Layout,
    names: stops::Names,
    n: usize,
    last: bool,
) -> Entity {
    let height = if kit.m.touch() {
        kit.m.hit
    } else {
        kit.m.scaled(34.0)
    };
    let cells = commands
        .spawn((
            Node {
                min_height: px_fixed(height),
                flex_grow: 1.0,
                align_items: AlignItems::Center,
                column_gap: px_fixed(layout.gap),
                border_radius: BorderRadius::all(px_fixed(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let blank = Cell::default();
    for (n, place) in layout.columns.iter().enumerate() {
        let cell = row.cells.get(place.at).unwrap_or(&blank);
        let drawn = draw_cell(commands, kit, cell, *place, n == 0 && row.opens.is_some());
        if n == 0
            && let Some(under) = layout.second.and_then(|at| row.cells.get(at))
        {
            let mut line = under.clone();
            if line.tone == Tone::Plain {
                line.tone = Tone::Quiet;
            }
            let lower = draw_cell(
                commands,
                kit,
                &line,
                Place {
                    apart: 0.0,
                    number: false,
                    wide: place.wide - place.apart,
                    ..*place
                },
                false,
            );
            commands.entity(drawn).add_child(lower);
        }
        commands.entity(cells).add_child(drawn);
    }
    if let Some(card) = row.cells.iter().find_map(|cell| cell.card) {
        commands.entity(cells).insert(hover_of_index(card));
    }
    if let Some(act) = &row.opens {
        let (ground, icon, ink) = if row.chosen {
            (kit.look().selected, "\u{f00c}", kit.look().accent)
        } else {
            (Color::NONE, "\u{f054}", kit.look().muted)
        };
        commands.entity(cells).remove::<Pickable>().insert((
            Action::Do(act.clone()),
            stops::nth(names.rows, n * BEHIND),
            BackgroundColor(ground),
            baylee_client_kit::feel::Feel::tinting_to(ground, kit.look().hover),
        ));
        commands.entity(cells).with_child((
            Text::new(icon),
            icon_tf(kit.fonts, kit.m.small * 0.72),
            TextColor(ink),
            Node {
                margin: UiRect {
                    left: Val::Auto,
                    right: kit.m.px(3.0),
                    ..default()
                },
                ..default()
            },
            Pickable::IGNORE,
        ));
    }
    let line = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: px_fixed(layout.gap),
                border: UiRect::bottom(px_fixed(if last { 0.0 } else { 1.0 })),
                ..default()
            },
            BorderColor::all(kit.look().border.with_alpha(0.18)),
            Pickable::IGNORE,
        ))
        .add_child(cells)
        .id();
    if layout.behind > 0.0 {
        let behind = presses(commands, kit, row, layout, names, n);
        commands.entity(line).add_child(behind);
    }
    line
}

/// A card's picture in a row, in pixels of the page's size.
const PICTURE: (f32, f32) = (28.0, 39.0);

/// The picture, `left` from its cell's edge and in the middle of its height.
fn card_picture(commands: &mut Commands, card: u32, left: f32, (wide, high): (f32, f32)) -> Entity {
    let picture = HoverCard {
        // Every row here says it in words.
        waiting: None,
        ..hover_of_index(card)
    };
    let [width, height, radius] = [wide, high, 3.0].map(px_fixed);
    let picture = spawn_sized(commands, &picture, width, height, radius);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(left),
                top: px_fixed(0.0),
                bottom: px_fixed(0.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(picture)
        .id()
}

fn draw_cell(commands: &mut Commands, kit: Kit, cell: &Cell, place: Place, first: bool) -> Entity {
    let words = commands
        .spawn((
            Text::new(&cell.text),
            figures(if first {
                tf_bold(kit.fonts, size(kit))
            } else {
                tf(kit.fonts, size(kit))
            }),
            TextColor(ink(kit, cell.tone)),
            TextLayout::no_wrap(),
            ElideText::new(&cell.text),
            Pickable::IGNORE,
        ))
        .id();
    let clip = commands
        .spawn((
            Node {
                width: percent(100),
                overflow: Overflow::clip_x(),
                justify_content: if place.number {
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::FlexStart
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(words)
        .id();
    // A card's picture stands before its name, and the words keep clear of it.
    let (wide, high) = (kit.m.scaled(PICTURE.0), kit.m.scaled(PICTURE.1));
    let clear = if cell.card.is_some() {
        wide + kit.m.scaled(10.0)
    } else {
        0.0
    };
    let drawn = commands
        .spawn((
            Node {
                width: px_fixed(place.wide),
                min_height: px_fixed(if cell.card.is_some() { high + 8.0 } else { 0.0 }),
                padding: UiRect::left(px_fixed(place.apart + clear)),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(clip)
        .id();
    if let Some(card) = cell.card {
        let picture = card_picture(commands, card, place.apart, (wide, high));
        commands.entity(drawn).add_child(picture);
    }
    if let Some(hint) = &cell.hint {
        blocks::hinted(commands, kit, drawn, hint);
    }
    if let Some(label) = &cell.caption {
        commands.entity(drawn).with_child((
            Text::new(label),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            TextLayout::no_wrap(),
            ElideText::new(label),
            Node {
                max_width: percent(100),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ));
    }
    if let Some(share) = cell.bar {
        let bar = share_bar(commands, kit, place.apart, share);
        commands.entity(drawn).add_child(bar);
    }
    drawn
}

/// A share of the whole as a bar: under the words and out of their way, for they
/// stand on one line with the row's others.
fn share_bar(commands: &mut Commands, kit: Kit, left: f32, share: f32) -> Entity {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(left),
                right: px_fixed(0.0),
                bottom: px_fixed(-4.0),
                height: px_fixed(3.0),
                border_radius: BorderRadius::all(px_fixed(1.5)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(kit.look().skeleton),
            Pickable::IGNORE,
        ))
        .with_child((
            Node {
                width: percent(share * 100.0),
                height: percent(100),
                border_radius: BorderRadius::all(px_fixed(1.5)),
                ..default()
            },
            BackgroundColor(super::paint::HUES[0]),
            Pickable::IGNORE,
        ))
        .id()
}

/// The buttons behind a row, the one that ends something last and apart.
fn presses(
    commands: &mut Commands,
    kit: Kit,
    row: &Row,
    layout: &Layout,
    names: stops::Names,
    n: usize,
) -> Entity {
    let behind = commands
        .spawn((
            Node {
                width: px_fixed(layout.behind),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let alone = layout.single;
    for (at, press) in row.presses.iter().take(BEHIND - 1).enumerate() {
        let item = n * BEHIND + at + 1;
        let Control::Press {
            text,
            act,
            weight,
            off,
            sign,
        } = press
        else {
            continue;
        };
        // One under the other they are of one width.
        let button = if alone {
            controls::button_compact_wide
        } else {
            controls::button_compact_squared
        };
        // A list full of red buttons says nothing: what is to be thought
        // about is red in the question that follows.
        let drawn = button(
            commands,
            kit,
            sign.map(blocks::stands).or_else(|| blocks::icon(act)),
            if sign.is_some() { "" } else { text },
            Weight::Secondary,
            off.as_deref().map_or(Live::Yes, Live::No),
            (Action::Do(act.clone()), stops::nth(names.rows, item)),
        );
        if sign.is_some() {
            controls::attach_tooltip(commands, drawn, kit, text);
            commands.entity(drawn).insert(controls::FocusTooltip);
        }
        let apart = if *weight == sheet::Weight::Danger && at > 0 {
            kit.m.scaled(10.0)
        } else {
            0.0
        };
        // As high as the row: a finger's place reaches over its lines.
        let above = if kit.m.touch() {
            0.0
        } else {
            ((kit.m.scaled(33.0) - kit.m.hit) * 0.5).min(0.0)
        };
        commands
            .entity(drawn)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.margin = UiRect {
                    left: px_fixed(apart),
                    ..UiRect::vertical(px_fixed(above))
                };
                node.flex_grow = if alone { 1.0 } else { 0.0 };
            });
        commands.entity(behind).add_child(drawn);
    }
    behind
}
