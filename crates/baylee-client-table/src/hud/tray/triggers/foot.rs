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
/// same, offered while such a question stands: drawn as a switch, with its
/// words where the line has room for them.
fn spawn_skip(commands: &mut Commands, drawn: &Drawn<'_>, look: Look, room: f32) -> Option<Entity> {
    /// The writing beside the switch.
    const SIZE: f32 = 12.0;
    /// The switch itself, and the air round both.
    const SWITCH: f32 = 20.0;
    const AIR: f32 = 6.0;
    if !drawn.sheet.makes_no_difference() {
        return None;
    }
    let lang = drawn.lang;
    let pen = drawn.pen(look);
    let on = drawn.sheet.desk.skips_same;
    let name = Phrase::TriggerSkipSame.text(lang);
    let ink = if on { Color::WHITE } else { SOFT };
    let glyph = if on { '\u{f205}' } else { '\u{f204}' };
    let glyph = mark(commands, pen, glyph, 15.0, ink);
    let high = if look.touch { look.finger } else { 24.0 };
    let skip = commands
        .spawn((
            TriggerPress::SkipSame,
            UiButton,
            Node {
                height: look.px(high),
                min_width: look.px(high),
                padding: UiRect::horizontal(look.px(AIR)),
                // As high as the line it stands in.
                margin: UiRect::vertical(look.px(if look.touch { 0.0 } else { -3.0 })),
                column_gap: look.px(AIR),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: btn_radius(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, KEY_LIT),
            Hint(format!("{name}\n{}", Phrase::TriggerSkipSameTip.text(lang))),
        ))
        .add_child(glyph)
        .id();
    if outlook::wide(name, SIZE) + SWITCH + 3.0 * AIR <= room {
        let words = say(commands, pen, name, (SIZE, ink), false, false);
        commands.entity(skip).add_child(words);
    }
    Some(skip)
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
    // What the count and the end of it leave of the line.
    let room = if look.short {
        0.0
    } else {
        look.width - 2.0 * SIDE - 90.0 - outlook.total_width(drawn)
    };
    if let Some(skip) = spawn_skip(commands, drawn, look, room) {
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
        Some(spawn_anyway(commands, drawn, look, false))
    } else {
        // What another player's triggers do is nothing to keep.
        drawn
            .sheet
            .is_own()
            .then(|| spawn_reach(commands, drawn, look, pile))
    };
    if let Some(left) = left {
        commands.entity(acts).add_child(left);
    }
    let confirm = spawn_confirm(commands, drawn, look, pile, false);
    commands.entity(acts).add_child(confirm);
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

/// The height of what stands in the foot's line of buttons. The four parts of
/// the reach are held in a line of their own, and are a finger's inside it.
const fn high(look: Look) -> f32 {
    if look.touch {
        look.finger + rim(look)
    } else {
        36.0
    }
}

/// What the line round the reach takes of its height. However small the sheet
/// is drawn, a line is no thinner than a pixel of the screen, and a finger is
/// 44 of them.
const fn rim(look: Look) -> f32 {
    (look.finger / 22.0).max(2.0)
}

/// The side of one part of the reach.
const fn segment(look: Look) -> f32 {
    if look.touch { look.finger } else { 44.0 }
}

/// The writing of a part, its mark with the gap after it, and the air round
/// both.
const PART_SIZE: f32 = 12.5;
const PART_MARK: f32 = 23.0;
const PART_AIR: f32 = 5.5;

/// How wide the four parts are that say their names, where the line has room
/// for them beside the button: all as wide as the widest, or each as wide as
/// its own name where only that fits.
fn worded(drawn: &Drawn<'_>, look: Look) -> Option<[f32; 4]> {
    if look.short {
        return None;
    }
    named(drawn.lang, look.width - 2.0 * SIDE - 2.0)
}

/// The same in a line this long.
fn named(lang: Lang, line: f32) -> Option<[f32; 4]> {
    let own = Reach::ALL.map(|reach| {
        outlook::known(told(reach).1.text(lang), PART_SIZE) + PART_MARK + 2.0 * PART_AIR
    });
    // The button's longest words, and the air it keeps.
    let button = [Reach::Game, Reach::Always]
        .into_iter()
        .map(|reach| outlook::known(&confirms(lang, reach), 14.0))
        .fold(0.0, f32::max)
        + 2.0 * 14.0;
    let widest = own.into_iter().fold(0.0, f32::max);
    let room = line - 2.0 - GAP - button;
    [[widest; 4], own]
        .into_iter()
        .find(|parts| parts.iter().sum::<f32>() <= room)
}

/// The parts' widths, with their names or without.
fn parts(drawn: &Drawn<'_>, look: Look) -> [f32; 4] {
    worded(drawn, look).unwrap_or([segment(look); 4])
}

/// How far the answer reaches: four parts, which never move, each
/// with its name where there is room. What the chosen one is called stands on
/// the button that acts on it.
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
    let worded = worded(drawn, look).is_some();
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
    for (reach, width) in Reach::ALL.into_iter().zip(parts(drawn, look)) {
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
                    width: look.px(width),
                    column_gap: look.px(6),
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
        if worded {
            let name = say(
                commands,
                pen,
                name.text(lang),
                (PART_SIZE, ink),
                false,
                false,
            );
            commands.entity(part).add_child(name);
        }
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
    // As wide as the four parts without their names, and never the larger of
    // the two buttons.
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

/// What the button says where it does more than send.
fn confirms(lang: Lang, reach: Reach) -> String {
    format!(
        "{} \u{b7} {}",
        Phrase::BrowseConfirm.text(lang),
        told(reach).1.text(lang)
    )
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
    // The common case is one word: what the player always does is not said,
    // unless it lays a rule. Nobody lays one without having read it. Where the
    // reach has no words of its own the button has them.
    let unsaid = !slim && drawn.sheet.is_own() && worded(drawn, look).is_none();
    let says = if takes {
        Phrase::TriggerSortTake.text(lang).to_owned()
    } else if reach.rules()
        || unsaid
        || (reach != Reach::Once && reach != drawn.sheet.usual_reach())
    {
        confirms(lang, reach)
    } else {
        Phrase::BrowseConfirm.text(lang).to_owned()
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

#[cfg(test)]
mod tests {
    use super::*;

    /// On a desk the reaches say their names in every language.
    #[test]
    fn the_widest_sheet_has_room_for_every_reach_by_name() {
        let line = super::super::WIDEST - 2.0 * SIDE - 2.0;
        for lang in Lang::ALL {
            assert!(named(lang, line).is_some(), "{lang:?}");
            assert_eq!(named(lang, line / 2.0), None, "{lang:?}");
        }
    }
}
