//! Only typed references from this question can be interacted with.
use super::{Action, Kit, Questions, controls, paragraph, surfaces};
use crate::{LogMarkKind, log_assistant::cards};
use baylee_client_core::i18n::Phrase;
use baylee_client_kit::tokens;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Link(Color, f32);

pub(super) fn tint(
    mut links: Query<
        (&Link, &PickingInteraction, &mut BackgroundColor),
        Changed<PickingInteraction>,
    >,
) {
    for (Link(ink, rest), interaction, mut fill) in &mut links {
        let boost = match interaction {
            PickingInteraction::Pressed => 0.23,
            PickingInteraction::Hovered => 0.12,
            PickingInteraction::None => 0.,
        };
        fill.set_if_neq(BackgroundColor(ink.with_alpha(rest + boost)));
    }
}

pub(super) fn group(commands: &mut Commands) -> Entity {
    commands
        .spawn(Node {
            width: percent(100),
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: px(6),
            row_gap: px(6),
            ..default()
        })
        .id()
}

/// Keep the entire set, number and finish readable even for long names.
pub(super) fn link(
    commands: &mut Commands,
    kit: Kit,
    title: &str,
    tint: Color,
    on: bool,
    action: impl Bundle,
) -> Entity {
    let label = paragraph(commands, kit, title, false);
    commands
        .entity(label)
        .insert((TextColor(tint), Pickable::IGNORE));
    commands
        .spawn((
            PickingInteraction::default(),
            Link(tint, if on { 0.19 } else { 0.055 }),
            Pickable::default(),
            Node {
                min_height: px(kit.m.hit),
                max_width: percent(100),
                padding: UiRect::axes(px(12), px(6)),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BorderColor::all(tint.with_alpha(if on { 0.91 } else { 0.35 })),
            BackgroundColor(tint.with_alpha(if on { 0.19 } else { 0.055 })),
            action,
        ))
        .add_child(label)
        .id()
}

pub(super) fn picker(commands: &mut Commands, kit: Kit, q: &Questions) -> Entity {
    let column = commands
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            ..default()
        })
        .id();
    let heading = Phrase::LogLinkPrint.fill(kit.lang(), &[&q.selected.len().to_string()]);
    let caption = paragraph(commands, kit, &heading, true);
    let links = group(commands);
    for (i, card) in q.cards.iter().enumerate() {
        let selected = q.selected.contains(&i);
        let title = if selected {
            format!("✓  {}", card.label(kit.lang()))
        } else {
            card.label(kit.lang())
        };
        let enabled = selected || q.selected.len() < 8;
        let tint = if selected {
            tokens::ACCENT
        } else if enabled {
            tokens::INK
        } else {
            tokens::MUTED
        };
        let chip = link(commands, kit, &title, tint, selected, Action::Select(i));
        if !enabled {
            commands.entity(chip).insert(controls::Disabled);
        }
        cards::wire_card(commands, chip, card);
        commands.entity(links).add_child(chip);
    }
    commands.entity(column).add_children(&[caption, links]);
    column
}

fn kind(mark: LogMarkKind) -> Phrase {
    match mark {
        LogMarkKind::Cause => Phrase::LogCause,
        LogMarkKind::Effect => Phrase::LogEffect,
        LogMarkKind::Error => Phrase::LogError,
        LogMarkKind::Note => Phrase::LogNote,
    }
}

pub(super) fn history(commands: &mut Commands, kit: Kit, q: &Questions, body: &mut Vec<Entity>) {
    let thread = &q.thread;
    if thread.history.is_empty() {
        return;
    }
    let label = Phrase::LogThread.fill(kit.lang(), &[&thread.history.len().to_string()]);
    body.push(controls::chip(
        commands,
        kit,
        &label,
        thread.expanded,
        None,
        false,
        Action::History,
    ));
    if thread.expanded {
        for pair in thread.history.iter().rev() {
            let panel = surfaces::panel(commands, kit, percent(100));
            let question = paragraph(commands, kit, &pair.question, true);
            let reply = paragraph(commands, kit, &pair.answer, false);
            commands.entity(panel).add_children(&[question, reply]);
            body.push(panel);
        }
    }
}

pub(super) fn response(commands: &mut Commands, kit: Kit, q: &Questions, answer: &str) -> Entity {
    let panel = surfaces::panel(commands, kit, percent(100));
    let heading = group(commands);
    let title = controls::label(
        commands,
        kit,
        Phrase::LogExplanationTitle.text(kit.lang()),
        kit.m.head,
        tokens::ACCENT,
    );
    let copy = controls::chip(
        commands,
        kit,
        q.copied.unwrap_or(Phrase::CopyToClipboard).text(kit.lang()),
        q.copied == Some(Phrase::UpdateCopied),
        None,
        false,
        Action::CopyAnswer,
    );
    let reply = controls::chip(
        commands,
        kit,
        Phrase::LogReply.text(kit.lang()),
        false,
        None,
        false,
        Action::Focus,
    );
    commands.entity(heading).add_children(&[title, reply, copy]);
    let text = paragraph(commands, kit, answer, false);
    if !q.thread.current.is_empty() {
        let prompt = paragraph(commands, kit, &q.thread.current, true);
        commands.entity(panel).add_child(prompt);
    }
    commands
        .entity(panel)
        .insert((
            super::motion::Reply,
            BorderColor::all(tokens::ACCENT.with_alpha(0.42)),
        ))
        .add_children(&[heading, text]);
    if !q.answer_cards.is_empty() {
        let group = group(commands);
        for &index in &q.answer_cards {
            if let Some(card) = q.cards.get(index) {
                let button = link(
                    commands,
                    kit,
                    &card.label(kit.lang()),
                    tokens::GOLD,
                    true,
                    (),
                );
                cards::wire_answer(commands, button, card);
                commands.entity(group).add_child(button);
            }
        }
        commands.entity(panel).add_child(group);
    }
    for (i, &(first, last, mark)) in q.evidence.iter().enumerate() {
        let label = kind(mark).text(kit.lang());
        let range = if first == last {
            format!("#{first}")
        } else {
            format!("#{first}–{last}")
        };
        let source = q.evidence_text.get(i).map_or("", String::as_str);
        let title = format!("{label}  {range}   ·   {source}");
        let button = link(commands, kit, &title, mark.color(), false, Action::Jump(i));
        commands.entity(panel).add_child(button);
    }
    panel
}
