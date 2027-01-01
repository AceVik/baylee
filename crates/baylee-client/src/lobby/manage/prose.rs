//! A report's decorations live inside its plate. Only a checked link
//! gets a button. Fences use the same viewer as a crash or a log line.

use super::blocks::{self, Room};
use super::{Action, code, draw::figures, look::Preview, stops};
use crate::shellkit::controls::{self, Kit};
use crate::shellkit::px_fixed;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::manage::desk::code::Language;
use baylee_client_core::manage::desk::prose::{self, Address, Part, Run};
use baylee_client_kit::fonts::{tf, tf_bold, tf_italic};
use bevy::prelude::*;
use bevy::text::{LineBreak, TextBackgroundColor};

/// A link and its real host have separate text layouts so even the
/// direction of the author's words cannot move the host into the label.
fn link(
    commands: &mut Commands,
    kit: Kit,
    label: &str,
    url: &Address,
    stop: crate::shellkit::focus::Stop,
) -> Entity {
    let words = |text: &str, colour| {
        (
            Text::new(text),
            tf_bold(kit.fonts, kit.m.text * 0.94),
            TextColor(colour),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            Node {
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        )
    };
    let address = commands.spawn(words(url.url(), kit.look().ink)).id();
    let tip = controls::tooltip_sheet(commands, kit, 360.0, &[address]);
    let button = commands
        .spawn((
            Node {
                max_width: percent(100),
                min_width: px_fixed(kit.m.hit),
                min_height: px_fixed(kit.m.hit),
                column_gap: kit.m.px(8.0),
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                padding: UiRect::horizontal(kit.m.px(6.0)),
                border_radius: BorderRadius::all(kit.m.px(6.0)),
                ..default()
            },
            Action::Look(Preview::Link(url.clone())),
            stop,
            controls::Tooltip(tip),
            controls::FocusTooltip,
            BackgroundColor(kit.look().opaque),
            baylee_client_kit::feel::Feel::tinting_to(kit.look().opaque, kit.look().control_hot),
        ))
        .id();
    commands
        .entity(button)
        .with_child((words(label, kit.look().ink), Underline))
        .with_child(words(url.host(), kit.look().accent));
    button
}

fn span(commands: &mut Commands, kit: Kit, body: Entity, size: f32, strong: bool, run: &Run) {
    let font = if run.style.code() {
        figures(tf(kit.fonts, size))
    } else if strong || run.style.bold() {
        tf_bold(kit.fonts, size)
    } else if run.style.italic() {
        tf_italic(kit.fonts, size)
    } else {
        tf(kit.fonts, size)
    };
    let mut child = commands.spawn((
        TextSpan::new(&run.text),
        font,
        TextColor(kit.look().ink),
        ChildOf(body),
    ));
    if run.style.struck() {
        child.insert(Strikethrough);
    }
    if run.style.code() {
        child.insert((
            TextBackgroundColor(kit.look().opaque),
            TextColor(kit.look().accent),
        ));
    }
}

struct Reader<'a> {
    room: Room<'a>,
    at: usize,
    links: usize,
    fences: usize,
}

impl Reader<'_> {
    fn words(&mut self, commands: &mut Commands, runs: &[Run], level: usize) -> Entity {
        let kit = self.room.kit;
        let size = kit.m.text
            * match level {
                0 => 0.96,
                1 => 1.36,
                2 => 1.2,
                _ => 1.06,
            };
        let row = commands
            .spawn((
                Node {
                    min_width: px_fixed(0.0),
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    row_gap: kit.m.px(2.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let mut current = None;
        for run in runs {
            if let Some(url) = &run.link {
                let stop = stops::nth(stops::part(self.at).rows, self.links);
                let button = link(commands, kit, &run.text, url, stop);
                commands.entity(row).add_child(button);
                self.links += 1;
                current = None;
            } else {
                let body = *current.get_or_insert_with(|| {
                    commands
                        .spawn((
                            Text::default(),
                            tf(kit.fonts, size),
                            TextColor(kit.look().ink),
                            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
                            // No least width: a text takes one it is given for the width
                            // it wants, and zero breaks it after every letter.
                            Node {
                                max_width: percent(100),
                                ..default()
                            },
                            Pickable::IGNORE,
                            ChildOf(row),
                        ))
                        .id()
                });
                span(commands, kit, body, size, level > 0, run);
            }
        }
        row
    }

    fn paragraph(&mut self, commands: &mut Commands, part: &Part) -> Entity {
        let Part::Words {
            level,
            quote,
            indent,
            marker,
            runs,
        } = part
        else {
            unreachable!()
        };
        let kit = self.room.kit;
        let left = ((*indent + *quote) as f32 * kit.m.text).min(self.room.wide * 0.22);
        let row = commands
            .spawn((
                Node {
                    margin: UiRect::left(px_fixed(left)),
                    border: UiRect::left(px_fixed(if *quote > 0 { 3.0 } else { 0.0 })),
                    padding: UiRect::left(kit.m.px(if *quote > 0 { 9.0 } else { 0.0 })),
                    column_gap: kit.m.px(8.0),
                    // The words beside the marker take what is left of the plate's width.
                    align_self: AlignSelf::Stretch,
                    ..default()
                },
                BorderColor::all(kit.look().accent),
                Pickable::IGNORE,
            ))
            .id();
        if !marker.is_empty() {
            commands.entity(row).with_child((
                Text::new(marker),
                figures(tf_bold(kit.fonts, kit.m.text * 0.96)),
                TextColor(kit.look().accent),
                Pickable::IGNORE,
            ));
        }
        let text = self.words(commands, runs, *level);
        commands.entity(row).add_child(text);
        row
    }

    fn table(&mut self, commands: &mut Commands, rows: &[Vec<Vec<Run>>]) -> Entity {
        let kit = self.room.kit;
        let table = commands
            .spawn((
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (i, cells) in rows.iter().enumerate() {
            let stacked = (self.room.wide / cells.len() as f32) < kit.m.hit + kit.m.scaled(12.0);
            let colour = if i == 0 {
                kit.look().selected
            } else {
                kit.look().opaque.with_alpha(0.55)
            };
            let row = commands
                .spawn((
                    Node {
                        width: percent(100),
                        flex_direction: if stacked {
                            FlexDirection::Column
                        } else {
                            FlexDirection::Row
                        },
                        ..default()
                    },
                    BackgroundColor(colour),
                    Pickable::IGNORE,
                    ChildOf(table),
                ))
                .id();
            for cell in cells {
                let content = self.words(commands, cell, if i == 0 { 4 } else { 0 });
                commands.entity(row).with_children(|c| {
                    c.spawn((
                        Node {
                            min_width: px_fixed(0.0),
                            flex_grow: 1.0,
                            flex_basis: if stacked { Val::Auto } else { px_fixed(0.0) },
                            padding: UiRect::all(kit.m.px(5.0)),
                            border: UiRect::all(px_fixed(0.5)),
                            ..default()
                        },
                        BorderColor::all(kit.look().border.with_alpha(0.36)),
                        Pickable::IGNORE,
                    ))
                    .add_child(content);
                });
            }
        }
        table
    }

    fn part(&mut self, commands: &mut Commands, part: &Part) -> Entity {
        let kit = self.room.kit;
        match part {
            Part::Rule => commands
                .spawn((
                    Node {
                        width: percent(100),
                        height: px_fixed(1.0),
                        ..default()
                    },
                    BackgroundColor(kit.look().border),
                    Pickable::IGNORE,
                ))
                .id(),
            Part::Words { .. } => self.paragraph(commands, part),
            Part::Table(rows) => self.table(commands, rows),
            Part::Code(lang, text) => {
                let title = match lang {
                    Language::Plain | Language::Diff => Phrase::ManageText.text(kit.lang()),
                    Language::Json => "JSON",
                    Language::Toml => "TOML",
                    Language::Log => Phrase::ManageLogTitle.text(kit.lang()),
                    Language::Sql => "SQL",
                    Language::Rust => "Rust",
                };
                self.fences += 1;
                code::draw(
                    commands,
                    self.room,
                    *lang,
                    text,
                    title,
                    stops::part(self.at + self.fences),
                )
            }
        }
    }
}

pub(super) fn draw(commands: &mut Commands, mut room: Room, text: &str, at: usize) -> Entity {
    let kit = room.kit;
    let card = blocks::card(commands, kit);
    room.wide -= blocks::rim(kit);
    let doc = prose::read(text);
    let mut reader = Reader {
        room,
        at,
        links: 0,
        fences: 0,
    };
    for part in &doc.parts {
        let entity = reader.part(commands, part);
        commands.entity(card).add_child(entity);
    }
    if doc.cut {
        commands.entity(card).with_child((
            Text::new(Phrase::ManageProseCut.text(kit.lang())),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().accent),
            Pickable::IGNORE,
        ));
    }
    card
}
