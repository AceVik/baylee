//! The sheet's foot: how many wait and what the order leads to, and under it
//! how far the answer reaches beside the button that sends it.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use baylee_client_core::triggerorder::rule::NoRule;

use crate::hud::{PromptAction, PromptButton};

/// How many triggers wait.
pub(super) fn spawn_count(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Entity {
    let count = drawn.grid.view.trigger_order.len().to_string();
    say(
        commands,
        drawn.pen(look),
        &Phrase::TriggerSortCount.fill(drawn.lang, &[&count]),
        (13.0, palette::DOCK_INK),
        true,
        false,
    )
}

pub(super) fn spawn_foot(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    pile: &[ObjectId],
    outlook: &outlook::Outlook,
) -> Entity {
    let foot = commands
        .spawn((
            Node {
                flex_direction: if look.short {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                align_items: if look.short {
                    AlignItems::Center
                } else {
                    AlignItems::Stretch
                },
                row_gap: look.px(GAP),
                column_gap: look.px(GAP),
                padding: UiRect::axes(look.px(SIDE), look.px(if look.short { 5.0 } else { 11.0 })),
                border: UiRect::top(look.px(1)),
                border_radius: BorderRadius::bottom(look.px(RADIUS - 1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            crate::hud::ledge::log::log_head_ground(),
            BorderColor::all(palette::LOG_GLASS_RULE),
            Pickable::IGNORE,
        ))
        .id();
    let sums = line(commands, look, GAP, JustifyContent::SpaceBetween);
    let count = spawn_count(commands, drawn, look);
    let total = outlook::spawn_total(commands, drawn, look, outlook);
    commands.entity(sums).add_children(&[count, total]);
    let acts = line(commands, look, GAP, JustifyContent::Center);
    commands
        .entity(acts)
        .entry::<Node>()
        .and_modify(move |mut node| node.flex_grow = 1.0);
    let reach = spawn_reach(commands, drawn, look, pile);
    let confirm = spawn_confirm(commands, drawn, look);
    commands.entity(acts).add_children(&[reach, confirm]);
    commands.entity(foot).add_children(&[sums, acts]);
    foot
}

/// The mark, the name and the sentence of a reach.
pub(super) const fn told(reach: Reach) -> (char, Phrase, Phrase) {
    match reach {
        Reach::Once => (
            '\u{f256}',
            Phrase::TriggerReachOnce,
            Phrase::TriggerReachOnceTip,
        ),
        Reach::Suggest => (
            '\u{f02e}',
            Phrase::TriggerReachSuggest,
            Phrase::TriggerReachSuggestTip,
        ),
        Reach::Game => (
            '\u{f11b}',
            Phrase::TriggerReachGame,
            Phrase::TriggerReachGameTip,
        ),
        Reach::Always => (
            '\u{f534}',
            Phrase::TriggerReachAlways,
            Phrase::TriggerReachAlwaysTip,
        ),
    }
}

/// Why there is no rule for this order.
fn why_not(drawn: &Drawn<'_>, why: &NoRule) -> String {
    let named = |at: usize| {
        drawn
            .grid
            .view
            .trigger_order
            .get(at)
            .map_or_else(String::new, |trigger| row::name_of(drawn, trigger))
    };
    match why {
        NoRule::Nameless(at) => Phrase::TriggerNoRuleNameless.fill(drawn.lang, &[&named(*at)]),
        NoRule::Apart(at) => Phrase::TriggerNoRuleApart.fill(drawn.lang, &[&named(*at)]),
        NoRule::TooMany => Phrase::TriggerNoRuleTooMany.text(drawn.lang).to_owned(),
    }
}

/// How far the answer reaches: one control of four parts, of which the chosen
/// one says its name.
fn spawn_reach(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    pile: &[ObjectId],
) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let rule = drawn.sheet.rule_for(pile);
    let now = crate::triggersheet::reach_of(drawn.sheet, rule.is_ok());
    let control = commands
        .spawn((
            Node {
                height: look.px(look.key().max(36.0)),
                // Half the line, or on a low window what its words need.
                flex_grow: if look.short { 0.0 } else { 1.0 },
                flex_shrink: if look.short { 0.0 } else { 1.0 },
                flex_basis: if look.short { Val::Auto } else { look.px(0) },
                min_width: look.px(0),
                border: UiRect::all(look.px(1)),
                border_radius: btn_radius(),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND),
            BorderColor::all(palette::LOG_GLASS_RULE),
            Pickable::IGNORE,
        ))
        .id();
    for reach in Reach::ALL {
        let (glyph, name, says) = told(reach);
        let chosen = reach == now;
        let dead = reach.rules() && rule.is_err();
        let ink = if chosen {
            palette::CANDLE
        } else if dead {
            SOFT.with_alpha(0.38)
        } else {
            SOFT
        };
        let glyph = mark(commands, pen, glyph, 13.0, ink);
        let hint = match &rule {
            Err(why) if dead => format!("{}\n{}", name.text(lang), why_not(drawn, why)),
            _ => format!("{}\n{}", keyed(lang, name.text(lang), "M"), says.text(lang)),
        };
        let part = commands
            .spawn((
                Node {
                    height: percent(100),
                    width: if chosen {
                        Val::Auto
                    } else {
                        look.px(look.key().max(38.0))
                    },
                    flex_grow: if chosen { 1.0 } else { 0.0 },
                    min_width: look.px(0),
                    column_gap: look.px(8),
                    padding: UiRect::horizontal(look.px(8)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: btn_radius(),
                    ..default()
                },
                BackgroundColor(if chosen {
                    palette::CANDLE_WASH
                } else {
                    Color::NONE
                }),
                Hint(hint),
            ))
            .add_child(glyph)
            .id();
        if chosen {
            let words = say(
                commands,
                pen,
                name.text(lang),
                (13.0, palette::CANDLE),
                true,
                false,
            );
            commands.entity(part).add_child(words);
        }
        if dead {
            commands.entity(part).insert(Pickable::default());
        } else {
            commands.entity(part).insert((
                TriggerPress::Reach(reach),
                UiButton,
                if chosen {
                    Feel::tinting_to(palette::CANDLE_WASH, palette::CANDLE_WASH_LIT)
                } else {
                    Feel::tinting_to(Color::NONE, KEY_LIT)
                },
            ));
        }
        commands.entity(control).add_child(part);
    }
    control
}

fn spawn_confirm(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Entity {
    let words = say(
        commands,
        drawn.pen(look),
        Phrase::BrowseConfirm.text(drawn.lang),
        (14.0, palette::DOCK_GROUND),
        true,
        false,
    );
    commands
        .spawn((
            UiButton,
            PromptButton {
                decision_id: drawn.decision,
                action: PromptAction::Confirm,
            },
            Node {
                height: look.px(look.key().max(36.0)),
                flex_grow: 1.0,
                flex_basis: look.px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(palette::CANDLE),
            Feel::new(palette::CANDLE),
        ))
        .add_child(words)
        .id()
}
