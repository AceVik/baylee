use super::{DrawerRevision, DrawerZoom, FOLDED_SCALE, SheetPill, motion};
use crate::hud::hand::{HAND_ZONE_H, LEDGE_H};
use crate::hud::{Feel, MenuAction, MenuButton, UiFonts, glyph, icon_tf, palette, tf, tf_bold};
use crate::shellkit::phone;
use baylee_client_core::{Interaction, Prompt};
use bevy::prelude::*;

/// Where a phone's pill stands: in the middle of the bar's height.
pub(super) const IN_THE_BAR: f32 = HAND_ZONE_H - LEDGE_H + (phone::BAR - phone::CONTROL) * 0.5;

/// What a phone's bar leaves it between the step and the answers.
const ROOM: f32 = 48.0;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Summary {
    icon: char,
    count: Option<String>,
}

impl Summary {
    pub(super) fn of(question: &Interaction) -> Self {
        let picked = || question.selected().count() + question.selected_players().count();
        let (icon, count) = match question.prompt() {
            Prompt::DeclareAttackers => {
                (glyph::SEND, Some(question.assignments().len().to_string()))
            }
            Prompt::DeclareBlockers { .. } => (
                glyph::SHIELD,
                Some(question.assignments().len().to_string()),
            ),
            Prompt::ChooseTargets { max, .. } => {
                (glyph::BULLSEYE, Some(format!("{} / {max}", picked())))
            }
            Prompt::Discard { .. } | Prompt::BottomCards { .. } | Prompt::ChooseCards { .. } => (
                glyph::HAND,
                Some(match question.power_tally() {
                    Some((have, need)) => format!("{have} / {need}"),
                    None => picked().to_string(),
                }),
            ),
            _ => (glyph::CHECK, None),
        };
        Self { icon, count }
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    fonts: &UiFonts,
    words: &DrawerRevision,
    root: Entity,
) -> Entity {
    let panel = commands
        .spawn((
            SheetPill,
            DrawerZoom::default(),
            UiTransform {
                scale: Vec2::new(1.0, FOLDED_SCALE),
                translation: motion::from_bottom(FOLDED_SCALE),
                ..default()
            },
            MenuButton {
                action: MenuAction::FoldDecision,
            },
            Node {
                width: percent(if words.phone { ROOM } else { 86.0 }),
                max_width: px(520),
                grid_row: GridPlacement::start(1),
                grid_column: GridPlacement::start(1),
                padding: UiRect::horizontal(px(11)),
                align_items: AlignItems::Center,
                column_gap: px(9),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::top(px(8)),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND),
            BorderColor::all(palette::DOCK_EDGE),
            palette::elevation_upward(),
            Feel::new(palette::DOCK_GROUND),
        ))
        .id();
    fill(commands, fonts, words, panel);
    crate::hud::add_child_if_alive(commands, root, panel);
    panel
}

pub(super) fn fill(
    commands: &mut Commands,
    fonts: &UiFonts,
    words: &DrawerRevision,
    panel: Entity,
) {
    let (Some(head), Some(summary)) = (&words.head, &words.compact) else {
        return;
    };
    let height = words.controls.hit.max(31.);
    commands
        .entity(panel)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.height = px(height);
        });
    let icon = |commands: &mut Commands, glyph: char| {
        commands
            .spawn((
                Text::new(glyph.to_string()),
                icon_tf(fonts, words.controls.size(12.0)),
                TextColor(palette::CANDLE),
                Pickable::IGNORE,
            ))
            .id()
    };
    let lead = icon(commands, summary.icon);
    // On a phone the pill is all that is said of a fight, so it says what
    // comes of it.
    let outcome = words.phone.then(|| words.review.as_ref()?.outcome());
    let title = outcome.flatten().unwrap_or_else(|| head.title.clone());
    let title = commands
        .spawn((
            Text::new(title),
            tf_bold(fonts, words.controls.size(13.0)),
            TextColor(palette::DOCK_INK),
            TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
            Node {
                min_width: px(0),
                flex_grow: 1.0,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    crate::hud::add_children_if_alive(commands, panel, &[lead, title]);
    for label in [summary.count.as_deref(), words.fold_cap.as_deref()]
        .into_iter()
        .flatten()
    {
        let stat = commands
            .spawn((
                Text::new(label.to_owned()),
                tf(fonts, words.controls.size(12.0)),
                TextColor(palette::DOCK_INK),
                Pickable::IGNORE,
            ))
            .id();
        crate::hud::add_child_if_alive(commands, panel, stat);
    }
    let restore = icon(commands, glyph::CHEVRON_UP);
    crate::hud::add_child_if_alive(commands, panel, restore);
}
