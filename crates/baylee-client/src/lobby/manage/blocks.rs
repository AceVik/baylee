//! The parts a page is made of: tiles, facts, notes, controls and the states a
//! part can be in. A table is [`super::table`]'s and a chart [`super::plot`]'s.

use super::draw::{figures, ink, sign, wide};
use super::{Action, gauges, lines, plot, stops, table};
use crate::hud::{glyph, tf};
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::Current;
use crate::shellkit::{px_fixed, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::desk::Act;
use baylee_client_core::manage::desk::plot::{tile_columns, tile_spans};
use baylee_client_core::manage::desk::sheet::{self, Block, Control, Fact, State, Tile, Tone, Way};
use baylee_client_kit::fonts::{icon_tf, tf_bold};
use bevy::prelude::*;

/// How a part is drawn, and how much room it has.
#[derive(Clone, Copy)]
pub(super) struct Room<'a> {
    pub(super) kit: Kit<'a>,
    pub(super) lang: Lang,
    /// From edge to edge.
    pub(super) wide: f32,
}

/// A part that stands, and what it was drawn from.
pub(super) enum Kept {
    Plain {
        block: Box<Block>,
        at: usize,
        entity: Entity,
    },
    Table(Box<table::Drawn>),
    Halves {
        entity: Entity,
        sides: Box<[Kept; 2]>,
    },
}

impl Kept {
    pub(super) fn entity(&self) -> Entity {
        match self {
            Self::Plain { entity, .. } | Self::Halves { entity, .. } => *entity,
            Self::Table(table) => table.entity(),
        }
    }
}

/// Whether two halves have room beside each other.
fn beside(room: Room) -> bool {
    !room.kit.m.on_a_phones_glass() && room.wide >= room.kit.m.scaled(720.0)
}

/// Brings the parts under `at` to what `blocks` say. What says the same stays
/// as it stands.
pub(super) fn renew(
    commands: &mut Commands,
    at: Entity,
    room: Room,
    blocks: &[Block],
    parts: &mut Vec<Kept>,
) {
    let mut name = 0;
    // On a phone the visit log alone can fill the screen. Put the current
    // figures and their comparison directly after the warnings.
    let mut ordered: Vec<_> = blocks.iter().collect();
    if room.kit.m.on_a_phones_glass()
        && let Some(at) = ordered.windows(3).position(|parts| {
            matches!(
                parts,
                [Block::Timeline(_), Block::Tiles(_), Block::Note(..)]
            )
        })
    {
        ordered[at..at + 3].rotate_left(1);
    }
    for (n, block) in ordered.into_iter().enumerate() {
        if let Some(part) = parts.get_mut(n) {
            if !same(commands, room, block, name, part) {
                commands.entity(part.entity()).try_despawn();
                *part = draw(commands, room, block, name);
                commands.entity(at).insert_children(n, &[part.entity()]);
            }
        } else {
            let part = draw(commands, room, block, name);
            commands.entity(at).add_child(part.entity());
            parts.push(part);
        }
        name += names_of(block);
    }
    for part in parts.drain(blocks.len().min(parts.len())..) {
        commands.entity(part.entity()).try_despawn();
    }
}

/// How many names for the keyboard a part takes ([`stops::part`]).
fn names_of(block: &Block) -> usize {
    match block {
        Block::Halves(a, b) => names_of(a) + names_of(b),
        Block::Prose { text } => baylee_client_core::manage::desk::prose::controls(text),
        Block::Plot(_)
        | Block::Code { .. }
        | Block::Picture { .. }
        | Block::Table(_)
        | Block::Controls(_)
        | Block::Settings(_)
        | Block::Wants(_)
        | Block::Timeline(_)
        | Block::State(_) => 1,
        _ => 0,
    }
}

/// Whether `part` stands as `block` says, once its rows were changed.
fn same(commands: &mut Commands, room: Room, block: &Block, at: usize, part: &mut Kept) -> bool {
    match (part, block) {
        (
            Kept::Plain {
                block: was,
                at: named,
                ..
            },
            block,
        ) => **was == *block && (*named == at || names_of(block) == 0),
        (Kept::Table(drawn), Block::Table(table)) => drawn.renew(commands, room, table, at),
        (Kept::Halves { entity, sides }, Block::Halves(a, b)) => {
            let half = half(room);
            for (n, (block, at)) in [(a, at), (b, at + names_of(a))].into_iter().enumerate() {
                let side = &mut sides[n];
                if !same(commands, half, block, at, side) {
                    commands.entity(side.entity()).try_despawn();
                    *side = draw(commands, half, block, at);
                    widen(commands, side.entity(), beside(room));
                    commands
                        .entity(*entity)
                        .insert_children(n, &[side.entity()]);
                }
            }
            true
        }
        _ => false,
    }
}

fn half(room: Room) -> Room {
    if beside(room) {
        Room {
            wide: (room.wide - room.kit.m.gap) * 0.5,
            ..room
        }
    } else {
        room
    }
}

/// Lets one of two halves take its half and no more.
fn widen(commands: &mut Commands, entity: Entity, beside: bool) {
    commands
        .entity(entity)
        .entry::<Node>()
        .and_modify(move |mut node| {
            if beside {
                node.width = Val::Auto;
                node.flex_grow = 1.0;
                node.flex_basis = px_fixed(0.0);
                node.min_width = px_fixed(0.0);
            }
        });
}

fn draw(commands: &mut Commands, room: Room, block: &Block, at: usize) -> Kept {
    let kit = room.kit;
    let entity = match block {
        Block::Table(table) => {
            return Kept::Table(Box::new(table::Drawn::new(commands, room, table, at)));
        }
        Block::Halves(a, b) => {
            let half = half(room);
            let sides = [
                draw(commands, half, a, at),
                draw(commands, half, b, at + names_of(a)),
            ];
            let row = commands
                .spawn((
                    Node {
                        width: percent(100),
                        flex_direction: if beside(room) {
                            FlexDirection::Row
                        } else {
                            FlexDirection::Column
                        },
                        align_items: AlignItems::Stretch,
                        column_gap: px_fixed(kit.m.gap),
                        row_gap: px_fixed(kit.m.gap),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            for side in &sides {
                widen(commands, side.entity(), beside(room));
                commands.entity(row).add_child(side.entity());
            }
            return Kept::Halves {
                entity: row,
                sides: Box::new(sides),
            };
        }
        Block::Heading(text) => heading(commands, kit, text),
        Block::Note(text, tone) => note(commands, kit, text, *tone),
        Block::Tiles(tiles) => all_tiles(commands, room, tiles),
        Block::Plot(plot) => plot::draw(commands, room, plot, stops::part(at)),
        Block::Controls(controls) => row_of(commands, room, controls, stops::part(at)),
        Block::Settings(controls) => settings(commands, room, controls, stops::part(at)),
        Block::Facts(facts) => all_facts(commands, room, facts),
        Block::Words { label, text } => words(commands, kit, label, text),
        Block::State(state) => state_of(commands, room, state, stops::part(at)),
        Block::Status(status) => {
            let line = note(commands, kit, &status.text, status.tone);
            if let Some(text) = &status.note {
                commands.entity(line).with_child((
                    Text::new(text),
                    figures(tf(kit.fonts, kit.m.small)),
                    TextColor(kit.look().muted),
                    Pickable::IGNORE,
                ));
            }
            line
        }
        Block::Wants(wants) => lines::wanting(commands, room, wants, stops::part(at)),
        Block::Timeline(timeline) => lines::happened(commands, room, timeline, stops::part(at)),
        Block::Gauges(of) => gauges::gauges(commands, kit, of),
        Block::Cores(of) => gauges::cores(commands, kit, of),
        Block::Prose { text } => super::prose::draw(commands, room, text, at),
        Block::Picture { source, alt } => super::picture::draw(commands, room, source, alt, at),
        Block::Code { lang, text, title } => {
            super::code::draw(commands, room, *lang, text, title, stops::part(at))
        }
    };
    Kept::Plain {
        block: Box::new(block.clone()),
        at,
        entity,
    }
}

/// The plate every part of the page stands on.
pub(super) fn card(commands: &mut Commands, kit: Kit) -> Entity {
    let phone = kit.m.on_a_phones_glass();
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(
                    px_fixed(inset(kit)),
                    kit.m.px(if phone { 5.0 } else { 12.0 }),
                ),
                row_gap: kit.m.px(if phone { 4.0 } else { 8.0 }),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(10.0)),
                ..default()
            },
            BackgroundColor(kit.look().control.with_alpha(0.62)),
            BorderColor::all(kit.look().border.with_alpha(0.28)),
            Pickable::IGNORE,
        ))
        .id()
}

/// What of a [`card`]'s width its rim and padding take.
pub(super) fn rim(kit: Kit) -> f32 {
    2.0 * (inset(kit) + 1.0)
}

fn inset(kit: Kit) -> f32 {
    kit.m
        .scaled(if kit.m.on_a_phones_glass() { 9.0 } else { 14.0 })
}

pub(super) fn heading(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    commands
        .spawn((
            Text::new(text),
            tf_bold(kit.fonts, kit.m.text * 1.06),
            TextColor(kit.look().ink),
            Node {
                margin: UiRect::top(kit.m.px(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A line of words, with a sign where it means more than it says.
pub(super) fn note(commands: &mut Commands, kit: Kit, text: &str, tone: Tone) -> Entity {
    let words = commands
        .spawn((
            Text::new(text),
            tf(kit.fonts, kit.m.small * 1.04),
            TextColor(if tone == Tone::Plain {
                kit.look().muted
            } else {
                ink(kit, tone)
            }),
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(sign) = sign(tone) {
        let mark = commands
            .spawn((
                Text::new(sign.to_string()),
                icon_tf(kit.fonts, kit.m.small),
                TextColor(ink(kit, tone)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_child(mark);
    }
    commands.entity(row).add_child(words);
    row
}

fn all_tiles(commands: &mut Commands, room: Room, tiles: &[Tile]) -> Entity {
    let kit = room.kit;
    let gap = kit.m.gap.min(kit.m.scaled(12.0));
    let least = tiles
        .iter()
        .map(|tile| {
            let note = tile
                .note
                .as_deref()
                .map_or(0.0, |note| wide(note, kit.m.small).min(kit.m.scaled(170.0)));
            wide(&tile.label, kit.m.small)
                .max(wide(&tile.value, kit.m.head) + kit.m.scaled(20.0))
                .max(note)
        })
        .fold(0.0_f32, f32::max);
    let least = (least + rim(kit) + 2.0).clamp(kit.m.scaled(142.0), kit.m.scaled(300.0));
    let most = ((room.wide + gap) / (least + gap)).floor().max(1.0) as usize;
    // On a wide page a few tiles are no banners.
    let limit = if kit.m.on_a_phones_glass() { 3 } else { 8 };
    let (parts, spans) = tile_spans(tiles.len(), most.min(limit));
    let grid = commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                grid_template_columns: RepeatedGridTrack::minmax(
                    u16::try_from(parts).unwrap_or(1),
                    MinTrackSizingFunction::Px(0.0),
                    MaxTrackSizingFunction::Fraction(1.0),
                ),
                grid_auto_rows: vec![GridTrack::fr(1.0)],
                column_gap: px_fixed(gap),
                row_gap: px_fixed(gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (tile, span) in tiles.iter().zip(spans) {
        let drawn = one_tile(commands, kit, tile);
        let span = GridPlacement::span(u16::try_from(span).unwrap_or(1));
        commands
            .entity(drawn)
            .entry::<Node>()
            .and_modify(move |mut node| node.grid_column = span);
        commands.entity(grid).add_child(drawn);
    }
    grid
}

pub(super) fn one_tile(commands: &mut Commands, kit: Kit, tile: &Tile) -> Entity {
    let plate = card(commands, kit);
    commands
        .entity(plate)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.row_gap = px_fixed(2.0);
            let pad = kit.m.px(if kit.m.on_a_phones_glass() { 5.0 } else { 9.0 });
            node.padding.top = pad;
            node.padding.bottom = pad;
        });
    let label = commands
        .spawn((
            Text::new(&tile.label),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ))
        .id();
    let value = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(sign) = sign(tile.tone) {
        commands.entity(value).with_child((
            Text::new(sign.to_string()),
            icon_tf(kit.fonts, kit.m.small),
            TextColor(ink(kit, tile.tone)),
            Pickable::IGNORE,
        ));
    }
    commands.entity(value).with_child((
        Text::new(&tile.value),
        figures(tf_bold(kit.fonts, kit.m.head)),
        TextColor(match tile.tone {
            Tone::Quiet => kit.look().muted,
            tone => ink(kit, tone),
        }),
        TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
        Pickable::IGNORE,
    ));
    commands.entity(plate).add_children(&[label, value]);
    if let Some(share) = tile.meter {
        let meter = meter(commands, kit, share, tile.tone);
        commands.entity(plate).add_child(meter);
    }
    if tile.change.is_none() && tile.note.is_none() {
        return plate;
    }
    let under = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(change) = &tile.change {
        let sign = match change.way {
            Way::Up => '\u{f0d8}',
            Way::Down => '\u{f0d7}',
            Way::Same => glyph::MINUS,
        };
        commands.entity(under).with_children(|under| {
            under.spawn((
                Text::new(sign.to_string()),
                icon_tf(kit.fonts, kit.m.small),
                TextColor(ink(kit, change.tone)),
                Pickable::IGNORE,
            ));
            under.spawn((
                Text::new(&change.text),
                figures(tf_bold(kit.fonts, kit.m.small)),
                TextColor(ink(kit, change.tone)),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
        });
    }
    if let Some(note) = &tile.note {
        commands.entity(under).with_child((
            Text::new(note),
            figures(tf(kit.fonts, kit.m.small)),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ));
    }
    commands.entity(plate).add_child(under);
    plate
}

/// The colour of what is taken.
pub(super) fn filled(kit: Kit, tone: Tone) -> Color {
    match tone {
        Tone::Plain | Tone::Quiet => kit.look().accent,
        tone => ink(kit, tone),
    }
}

/// A share as a bar: how much of the whole is taken.
pub(super) fn meter(commands: &mut Commands, kit: Kit, share: f32, tone: Tone) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: kit.m.px(5.0),
                margin: UiRect::vertical(kit.m.px(3.0)),
                border_radius: BorderRadius::all(px_fixed(3.0)),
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
                border_radius: BorderRadius::all(px_fixed(3.0)),
                ..default()
            },
            BackgroundColor(filled(kit, tone)),
            Pickable::IGNORE,
        ))
        .id()
}

fn all_facts(commands: &mut Commands, room: Room, facts: &[Fact]) -> Entity {
    let kit = room.kit;
    let plate = card(commands, kit);
    let gap = kit.m.scaled(22.0);
    let inner = room.wide - rim(kit);
    let most = ((inner + gap) / (kit.m.scaled(232.0) + gap)).floor() as usize;
    let columns = tile_columns(facts.len(), most.clamp(1, 4));
    let columns = u16::try_from(columns).unwrap_or(1);
    commands
        .entity(plate)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.display = Display::Grid;
            node.grid_template_columns = RepeatedGridTrack::minmax(
                columns,
                MinTrackSizingFunction::Px(0.0),
                MaxTrackSizingFunction::Fraction(1.0),
            );
            node.column_gap = px_fixed(gap);
            node.row_gap = kit.m.px(12.0);
        });
    for fact in facts {
        let one = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: kit.m.px(1.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|one| {
                one.spawn((
                    Text::new(&fact.name),
                    tf(kit.fonts, kit.m.small),
                    TextColor(kit.look().muted),
                    Pickable::IGNORE,
                ));
                one.spawn((
                    Text::new(&fact.value),
                    figures(tf_bold(kit.fonts, kit.m.small * 1.12)),
                    TextColor(ink(kit, fact.tone)),
                    TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
                    Node {
                        max_width: percent(100),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            })
            .id();
        // A table cell's short form has a tooltip. Its detail page must
        // also give the full value to someone walking it with the keys.
        if let Some(hint) = &fact.hint
            && hint != &fact.value
        {
            commands.entity(one).with_child((
                Text::new(hint),
                tf(kit.fonts, kit.m.small),
                TextColor(kit.look().muted),
                TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
                Node {
                    max_width: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
        commands.entity(plate).add_child(one);
    }
    plate
}

/// Says `hint` beside `entity` while one points at it.
pub(super) fn hinted(commands: &mut Commands, kit: Kit, entity: Entity, hint: &str) {
    commands.entity(entity).insert(Pickable {
        should_block_lower: false,
        is_hoverable: true,
    });
    controls::attach_tooltip(commands, entity, kit, hint);
}

/// Somebody's own words, as they wrote them.
fn words(commands: &mut Commands, kit: Kit, label: &str, text: &str) -> Entity {
    let plate = card(commands, kit);
    commands.entity(plate).with_children(|plate| {
        plate.spawn((
            Text::new(label),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ));
        plate.spawn((
            Text::new(text),
            tf(kit.fonts, kit.m.text * 0.94),
            TextColor(kit.look().ink),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            Node {
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ));
    });
    plate
}

fn state_of(commands: &mut Commands, room: Room, state: &State, names: stops::Names) -> Entity {
    let kit = room.kit;
    let plate = card(commands, kit);
    let (sign, text) = match state {
        State::Loading => (glyph::HOURGLASS, Phrase::ManageReading.text(room.lang)),
        State::Empty(text) => (glyph::INFO, text.as_str()),
        State::Refused(text, _) => ('\u{f071}', text.as_str()),
    };
    let tone = if matches!(state, State::Refused(..)) {
        tokens::GOLD
    } else {
        kit.look().muted
    };
    let line = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(9.0),
                min_height: kit.m.px(28.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn((
                Text::new(sign.to_string()),
                icon_tf(kit.fonts, kit.m.text * 0.9),
                TextColor(tone),
                Pickable::IGNORE,
            ));
            line.spawn((
                Text::new(text),
                tf(kit.fonts, kit.m.text * 0.96),
                TextColor(if matches!(state, State::Refused(..)) {
                    kit.look().ink
                } else {
                    kit.look().muted
                }),
                Node {
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        })
        .id();
    commands.entity(plate).add_child(line);
    match state {
        // The shape of what is coming.
        State::Loading => {
            for share in [92.0, 74.0, 83.0] {
                let bar = commands
                    .spawn((
                        crate::shellkit::Role::Skeleton,
                        Node {
                            width: percent(share),
                            height: kit.m.px(12.0),
                            margin: UiRect::vertical(kit.m.px(3.0)),
                            border_radius: BorderRadius::all(px_fixed(6.0)),
                            ..default()
                        },
                        BackgroundColor(kit.look().skeleton),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(plate).add_child(bar);
            }
        }
        State::Refused(_, true) => {
            let again = Control::press(Phrase::ShellRetry.text(room.lang), Act::Retry);
            let row = row_of(commands, room, &[again], names);
            commands.entity(plate).add_child(row);
        }
        _ => {}
    }
    plate
}

/// Controls in a row, what cannot be taken back apart from the others.
fn row_of(
    commands: &mut Commands,
    room: Room,
    controls: &[Control],
    names: stops::Names,
) -> Entity {
    let kit = room.kit;
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.0),
                row_gap: kit.m.px(2.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mut item = 0;
    for control_ in controls {
        let (drawn, items) = control(commands, kit, room.wide, control_, names.rows, item);
        item += items;
        commands.entity(row).add_child(drawn);
    }
    row
}

/// What is set, a line each: its name at the left, what it is at the right.
fn settings(
    commands: &mut Commands,
    room: Room,
    controls: &[Control],
    names: stops::Names,
) -> Entity {
    let kit = room.kit;
    let plate = card(commands, kit);
    commands
        .entity(plate)
        .entry::<Node>()
        .and_modify(|mut node| node.row_gap = px_fixed(0.0));
    let mut item = 0;
    for (n, set) in controls.iter().enumerate() {
        let (label, bare) = match set {
            Control::Choice { label, options } => (
                label.clone().unwrap_or_default(),
                Control::Choice {
                    label: None,
                    options: options.clone(),
                },
            ),
            Control::Step { label, .. } => (label.clone(), set.clone()),
            other => (String::new(), other.clone()),
        };
        let words = commands
            .spawn((
                Text::new(label),
                tf(kit.fonts, kit.m.small * 1.06),
                TextColor(kit.look().ink),
                Node {
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let (drawn, items) = control(commands, kit, room.wide * 0.5, &bare, names.rows, item);
        item += items;
        let line = lines::ruled(commands, kit, kit.m.scaled(44.0), n + 1 == controls.len());
        commands.entity(line).add_children(&[words, drawn]);
        commands.entity(plate).add_child(line);
    }
    plate
}

/// What a press is drawn with beside its words.
pub(super) const fn icon(act: &Act) -> Option<char> {
    match act {
        Act::Back => Some(glyph::ARROW_LEFT),
        Act::Copy(_) | Act::Words(_) | Act::CopyReceipt => Some(glyph::COPY),
        Act::Link(_) => Some('\u{f08e}'),
        Act::Follow(_) => Some(glyph::EYE),
        Act::Retry => Some(glyph::REFRESH),
        _ => None,
    }
}

/// What stands for a row's button.
pub(super) const fn stands(sign: sheet::Sign) -> char {
    match sign {
        sheet::Sign::Chosen => glyph::CHECK,
        sheet::Sign::Choose => glyph::PLUS,
        sheet::Sign::Unread => '\u{f0e0}',
        sheet::Sign::Read => '\u{f2b6}',
    }
}

/// How heavy a press is drawn.
pub(super) const fn weight(weight: sheet::Weight) -> Weight {
    match weight {
        sheet::Weight::Plain => Weight::Secondary,
        sheet::Weight::First => Weight::Primary,
        // Filled is only the answer to the question it leads to.
        sheet::Weight::Danger => Weight::DangerOutline,
    }
}

/// One control, and how many places for the arrows it takes from `item` on.
pub(super) fn control(
    commands: &mut Commands,
    kit: Kit,
    room: f32,
    control: &Control,
    name: &'static str,
    item: usize,
) -> (Entity, usize) {
    match control {
        Control::Choice { label, options } => {
            let choice = choice(commands, kit, room, options, name, item);
            let drawn = match label {
                Some(label) => labelled(commands, kit, label, choice),
                None => choice,
            };
            (drawn, options.len())
        }
        Control::Press {
            text,
            act,
            weight: heavy,
            off,
            ..
        } => {
            let press = controls::button_compact_squared(
                commands,
                kit,
                icon(act),
                text,
                weight(*heavy),
                off.as_deref().map_or(Live::Yes, Live::No),
                (Action::Do(act.clone()), stops::nth(name, item)),
            );
            if *heavy == sheet::Weight::Danger {
                commands
                    .entity(press)
                    .entry::<Node>()
                    .and_modify(|mut node| node.margin.left = Val::Auto);
            }
            (press, 1)
        }
        // The search is the page's own, and stands over it.
        Control::Find(_) => (commands.spawn(Node::default()).id(), 0),
        // Its name stands before it ([`settings`]).
        Control::Step {
            value, less, more, ..
        } => {
            let step = |commands: &mut Commands, sign: &str, act: &Option<Act>, item: usize| {
                let live = if act.is_some() {
                    Live::Yes
                } else {
                    Live::No("")
                };
                let does = act.clone().map_or(Action::Nothing, Action::Do);
                controls::button_compact_squared(
                    commands,
                    kit,
                    None,
                    sign,
                    Weight::Secondary,
                    live,
                    (does, stops::nth(name, item)),
                )
            };
            let minus = step(commands, "\u{2212}", less, item);
            let plus = step(commands, "+", more, item + 1);
            let shown = commands
                .spawn((
                    Node {
                        width: kit.m.px(92.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child((
                    Text::new(value),
                    figures(tf_bold(kit.fonts, kit.m.text)),
                    TextColor(kit.look().ink),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            let row = commands
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: kit.m.px(4.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .add_children(&[minus, shown, plus])
                .id();
            (row, 2)
        }
    }
}

fn labelled(commands: &mut Commands, kit: Kit, label: &str, control: Entity) -> Entity {
    let words = controls::label(commands, kit, label, kit.m.small, kit.look().muted);
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[words, control])
        .id()
}

/// One of a few: in one track where they have room, else one chip after
/// another.
fn choice(
    commands: &mut Commands,
    kit: Kit,
    room: f32,
    options: &[(String, Act, bool)],
    name: &'static str,
    item: usize,
) -> Entity {
    let does = |n: usize| {
        let (_, act, on) = &options[n];
        (
            Action::Do(act.clone()),
            stops::nth(name, item + n),
            Current(*on),
        )
    };
    choice_with(commands, kit, room, options, does)
}

/// As [`choice`], with what each option carries.
pub(super) fn choice_with<B: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    room: f32,
    options: &[(String, Act, bool)],
    does: impl Fn(usize) -> B,
) -> Entity {
    let taken: f32 = options
        .iter()
        .map(|(text, ..)| (wide(text, kit.m.small) + kit.m.scaled(26.0)).max(kit.m.hit + 2.0))
        .sum();
    let on = options.iter().position(|(.., on)| *on);
    if taken <= room
        && let Some(on) = on
    {
        let words: Vec<&str> = options.iter().map(|(text, ..)| text.as_str()).collect();
        let group = controls::segmented_compact(commands, kit, &words, on, does);
        if kit.m.touch() {
            // The track's hit boxes extend above and below its face.
            let margin = (kit.m.hit - kit.m.scaled(28.0)).max(0.0) * 0.5;
            commands
                .entity(group)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.margin = UiRect::vertical(px_fixed(margin));
                });
        }
        return group;
    }
    chips_with(commands, kit, Chips::One, options, does)
}

/// What a row of chips is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Chips {
    /// One of them is on.
    One,
    /// Any number of them may be on.
    Any,
    /// What a field can be filled with.
    Offers,
}

/// Chips that wrap.
pub(super) fn chips_with<B: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    chips: Chips,
    options: &[(String, Act, bool)],
    does: impl Fn(usize) -> B,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                max_width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                row_gap: px_fixed(0.0),
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (n, (text, _, on)) in options.iter().enumerate() {
        let chip = match chips {
            Chips::One => controls::chip(commands, kit, text, *on, None, false, does(n)),
            Chips::Any => controls::tick_chip(commands, kit, text, *on, does(n)),
            Chips::Offers => controls::offer_chip(commands, kit, text, does(n)),
        };
        commands.entity(row).add_child(chip);
    }
    row
}
