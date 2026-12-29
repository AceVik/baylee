//! The sheet's foot: how many wait and what the order leads to, and under it
//! how far the answer reaches beside the button that sends it.
//!
//! What the button does is said on the button: it sends, it sends and keeps,
//! or, where the order on show gives the game away for certain, it takes the
//! suggestion instead.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use baylee_client_core::triggerorder::rule::NoRule;
use baylee_client_core::triggerorder::sheet::Pressing;

use crate::hud::{PromptAction, PromptButton};

/// The segment of the whole game, while the sheet points at it once.
#[derive(Component)]
pub struct TriggerGlow;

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

/// The switch that spares the player this question where its order is all the
/// same, offered while such a question stands.
fn spawn_skip(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Option<Entity> {
    drawn.sheet.makes_no_difference().then(|| {
        let lang = drawn.lang;
        let skip = key(
            commands,
            drawn.pen(look),
            look,
            '\u{f1f6}',
            TriggerPress::SkipSame,
            format!(
                "{}\n{}",
                Phrase::TriggerSkipSame.text(lang),
                Phrase::TriggerSkipSameTip.text(lang)
            ),
            if drawn.sheet.desk.skips_same {
                &Tells::On
            } else {
                &Tells::Ready
            },
        );
        if !look.touch {
            // As high as the line it stands in.
            commands
                .entity(skip)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.width = look.px(24);
                    node.height = look.px(24);
                    node.margin = UiRect::vertical(look.px(-3));
                });
        }
        skip
    })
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
    let counted = line(commands, look, 6.0, JustifyContent::FlexStart);
    let count = spawn_count(commands, drawn, look);
    commands.entity(counted).add_child(count);
    if let Some(skip) = spawn_skip(commands, drawn, look) {
        commands.entity(counted).add_child(skip);
    }
    let total = outlook::spawn_total(commands, drawn, look, outlook);
    commands.entity(sums).add_children(&[counted, total]);
    let acts = line(commands, look, GAP, JustifyContent::Center);
    commands
        .entity(acts)
        .entry::<Node>()
        .and_modify(move |mut node| node.flex_grow = 1.0);
    let pressing = drawn.sheet.pressing(pile);
    let left = if matches!(pressing, Pressing::Takes(_)) {
        spawn_anyway(commands, drawn, look, false)
    } else {
        spawn_reach(commands, drawn, look, pile)
    };
    let confirm = spawn_confirm(commands, drawn, look, pile, false);
    commands.entity(acts).add_children(&[left, confirm]);
    commands.entity(foot).add_children(&[sums, acts]);
    foot
}

/// The mark, the name and the sentence of a reach.
pub(in crate::hud) const fn told(reach: Reach) -> (char, Phrase, Phrase) {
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

/// The height of what stands in the foot's line of buttons.
const fn high(look: Look) -> f32 {
    if look.touch { look.finger } else { 36.0 }
}

/// The side of one part of the reach.
const fn segment(look: Look) -> f32 {
    if look.touch { look.finger } else { 44.0 }
}

/// How far the answer reaches: four parts of one size, which never move. What
/// the chosen one is called stands on the button that acts on it.
fn spawn_reach(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    pile: &[ObjectId],
) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let rule = drawn.sheet.rule_for(pile);
    let kept = drawn.sheet.gives_away(pile).is_none();
    let now = crate::triggersheet::reach_of(drawn.sheet, pile);
    let offers = drawn.sheet.offers_a_rule();
    let control = commands
        .spawn((
            Node {
                height: look.px(high(look)),
                flex_shrink: 0.0,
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
        let dead = (reach.rules() && rule.is_err()) || (reach != Reach::Once && !kept);
        let ink = if chosen {
            Color::WHITE
        } else if dead {
            SOFT.with_alpha(0.38)
        } else {
            SOFT
        };
        let glyph = mark(commands, pen, glyph, 14.0, ink);
        let hint = match &rule {
            _ if dead && !kept => format!(
                "{}\n{}",
                name.text(lang),
                Phrase::TriggerSortNotKept.text(lang)
            ),
            Err(why) if dead => format!("{}\n{}", name.text(lang), why_not(drawn, why)),
            _ => format!("{}\n{}", keyed(lang, name.text(lang), "M"), says.text(lang)),
        };
        let part = commands
            .spawn((
                Node {
                    height: percent(100),
                    width: look.px(segment(look)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(look.px(1.5)),
                    border_radius: btn_radius(),
                    ..default()
                },
                BackgroundColor(if chosen { KEY_LIT } else { Color::NONE }),
                BorderColor::all(Color::NONE),
                Hint(hint),
            ))
            .add_child(glyph)
            .id();
        if offers && reach == Reach::Game && !chosen {
            commands.entity(part).insert(TriggerGlow);
        }
        if dead {
            commands.entity(part).insert(Pickable::default());
        } else {
            commands.entity(part).insert((
                TriggerPress::Reach(reach),
                UiButton,
                if chosen {
                    Feel::tinting_to(KEY_LIT, KEY_BRIGHT)
                } else {
                    Feel::tinting_to(Color::NONE, KEY_LIT)
                },
            ));
        }
        commands.entity(control).add_child(part);
    }
    control
}

/// The quiet way past the warning: it sends the order on show. On the bar it
/// is its mark alone.
pub(super) fn spawn_anyway(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    slim: bool,
) -> Entity {
    let lang = drawn.lang;
    let pen = drawn.pen(look);
    let label = Phrase::TriggerSortAnyway.text(lang);
    let says = if slim {
        mark(commands, pen, '\u{f00c}', 13.0, RED)
    } else {
        say(commands, pen, label, (13.0, RED), true, false)
    };
    let four = 4.0 * segment(look) + 2.0;
    commands
        .spawn((
            UiButton,
            PromptButton {
                decision_id: drawn.decision,
                action: PromptAction::Confirm,
            },
            Node {
                height: look.px(high(look)),
                min_width: look.px(if slim { high(look) } else { four }),
                padding: UiRect::horizontal(look.px(if slim { 0.0 } else { 12.0 })),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(look.px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(RED.with_alpha(0.75)),
            Feel::tinting_to(Color::NONE, RED.with_alpha(0.14)),
            Hint(format!(
                "{}\n{}",
                keyed(lang, label, "Shift+Enter"),
                Phrase::TriggerSortAnywayTip.text(lang)
            )),
        ))
        .add_child(says)
        .id()
}

/// The one button in the accent's colour. On the bar it is as wide as its
/// words.
pub(super) fn spawn_confirm(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    pile: &[ObjectId],
    slim: bool,
) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let takes = matches!(drawn.sheet.pressing(pile), Pressing::Takes(_));
    let reach = crate::triggersheet::reach_of(drawn.sheet, pile);
    // The common case is one word: what the player always does is not said.
    let says = if takes {
        Phrase::TriggerSortTake.text(lang).to_owned()
    } else if reach == Reach::Once || reach == drawn.sheet.usual_reach() {
        Phrase::BrowseConfirm.text(lang).to_owned()
    } else {
        format!(
            "{} \u{b7} {}",
            Phrase::BrowseConfirm.text(lang),
            told(reach).1.text(lang)
        )
    };
    let words = say(
        commands,
        pen,
        &says,
        (14.0, palette::DOCK_GROUND),
        true,
        false,
    );
    let button = commands
        .spawn((
            UiButton,
            Node {
                height: look.px(high(look)),
                flex_grow: if slim { 0.0 } else { 1.0 },
                flex_basis: if slim { Val::Auto } else { look.px(0) },
                flex_shrink: if slim { 0.0 } else { 1.0 },
                padding: UiRect::horizontal(look.px(14)),
                column_gap: look.px(8),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(palette::CANDLE),
            Feel::new(palette::CANDLE),
        ))
        .id();
    if takes {
        let wand = mark(commands, pen, '\u{e2ca}', 13.0, palette::DOCK_GROUND);
        commands
            .entity(button)
            .insert(TriggerPress::Way(Way::Suggested))
            .add_child(wand);
    } else {
        commands.entity(button).insert(PromptButton {
            decision_id: drawn.decision,
            action: PromptAction::Confirm,
        });
    }
    commands.entity(button).add_child(words);
    button
}
