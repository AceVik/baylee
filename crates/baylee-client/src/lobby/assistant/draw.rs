//! What both places that ask draw alike under their prompt: one row of
//! constant height that holds the tiers and the provider's line, the
//! running job's progress, or the sentence the last ask left; and the
//! muted words that wrap inside it.

use super::{Action, Assist};
use crate::lobby::Press;
use crate::shellkit::controls::{self, Kit};
use crate::shellkit::focus::Stop;
use crate::shellkit::{px_fixed, tokens};
use baylee_client_core::assistant::{Task, tier_phrase};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

/// The row under a prompt for `task`; its tiers are the composite stop
/// `tiers_stop` (a table, an id), where the place has a focus order.
pub(crate) fn meta_row(
    commands: &mut Commands,
    kit: Kit,
    assist: &Assist,
    lang: Lang,
    task: Task,
    tiers_stop: Option<(&'static str, &'static str)>,
) -> Entity {
    let m = kit.m;
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: px_fixed(m.control.max(m.hit)),
                align_items: AlignItems::Center,
                column_gap: m.px(8.0),
                flex_wrap: FlexWrap::Wrap,
                row_gap: m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some((secs, limit)) = assist.progress(task) {
        let bar = progress_bar(commands, kit, secs, limit);
        let said = controls::label(
            commands,
            kit,
            &Phrase::AssistProgress.fill(lang, &[&secs.to_string(), &limit.to_string()]),
            m.small,
            tokens::MUTED,
        );
        commands.entity(said).insert(Node {
            flex_shrink: 0.0,
            ..default()
        });
        commands.entity(row).add_children(&[bar, said]);
        return row;
    }
    if let Some(sentence) = assist.core.said(task) {
        let said = wrapped(commands, kit, sentence.text(lang));
        commands.entity(row).add_child(said);
        return row;
    }
    let tiers = assist.tiers();
    if tiers.len() > 1 {
        let labels: Vec<&str> = tiers
            .iter()
            .map(|offered| tier_phrase(offered.tier).text(lang))
            .collect();
        let chosen = assist.core.tier();
        let selected = tiers
            .iter()
            .position(|offered| Some(offered.tier) == chosen)
            .unwrap_or(0);
        let picks: Vec<_> = tiers.iter().map(|offered| offered.tier).collect();
        let press = |at: usize| Press::Assist(Action::Tier(picks[at]));
        let segmented = match tiers_stop {
            Some((table, id)) => controls::segmented(commands, kit, &labels, selected, |at| {
                (
                    press(at),
                    Stop::item(table, id, u8::try_from(at).unwrap_or(0)),
                )
            }),
            None => controls::segmented(commands, kit, &labels, selected, press),
        };
        commands.entity(row).add_child(segmented);
    }
    let gap = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_child(gap);
    if let Some(via) = assist.via(lang) {
        let said = controls::label(commands, kit, &via, m.small, tokens::MUTED);
        // Once the sentence has been said in full, it stays a tooltip.
        if assist.privacy(lang).is_none()
            && let Some(tip) = assist.privacy_tip(lang)
        {
            controls::attach_tooltip(commands, said, kit, &tip);
        }
        commands.entity(row).add_child(said);
    }
    row
}

/// The running job's bar: 2 px, the accent filling the share of the limit
/// spent. Linear, one step a second; nothing spins.
fn progress_bar(commands: &mut Commands, kit: Kit, secs: u16, limit: u16) -> Entity {
    let share = if limit == 0 {
        0.0
    } else {
        f32::from(secs.min(limit)) / f32::from(limit)
    };
    let track = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: kit.m.px(60.0),
                height: px_fixed(2.0),
                border_radius: BorderRadius::all(px_fixed(1.0)),
                ..default()
            },
            BackgroundColor(tokens::TRACK_OFF),
            Pickable::IGNORE,
        ))
        .id();
    let fill = commands
        .spawn((
            Node {
                width: Val::Percent(share * 100.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::all(px_fixed(1.0)),
                ..default()
            },
            BackgroundColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(fill);
    track
}

/// Muted small words that wrap inside their row.
pub(crate) fn wrapped(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    let said = controls::label(commands, kit, text, kit.m.small, tokens::MUTED);
    commands.entity(said).insert((
        Node {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            min_width: px_fixed(0.0),
            ..default()
        },
        TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary),
    ));
    said
}
