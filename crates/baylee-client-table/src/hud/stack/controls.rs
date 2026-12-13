//! Stack controls.

#[allow(clippy::wildcard_imports)] // the stack panel shares one drawing vocabulary
use super::*;
use crate::ui_button::UiButton;

pub(in crate::hud) fn control_button(
    commands: &mut Commands,
    parent: Entity,
    label: &str,
    active: bool,
    fonts: &UiFonts,
) -> Entity {
    let button = commands
        .spawn((
            UiButton,
            Node {
                min_height: px(24),
                padding: UiRect::axes(px(8), px(3)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(4)),
                border: UiRect::all(px(1)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(if active {
                palette::CANDLE_WASH_LIT
            } else {
                palette::DIALOG_LIT
            }),
            BorderColor::all(if active {
                palette::CANDLE
            } else {
                palette::DIALOG_LINE
            }),
            children![(
                Text::new(label),
                tf(fonts, 11.0),
                TextColor(palette::INK),
                Pickable::IGNORE
            )],
        ))
        .id();
    commands.entity(parent).add_child(button);
    button
}

pub(in crate::hud) fn pass_check(
    commands: &mut Commands,
    fonts: &UiFonts,
    enabled: bool,
) -> Entity {
    commands
        .spawn((
            Node {
                width: px(14),
                height: px(14),
                margin: UiRect::right(px(6)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(3)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BorderColor::all(palette::CANDLE),
            Pickable::IGNORE,
            children![(
                Text::new(if enabled {
                    glyph::CHECK.to_string()
                } else {
                    String::new()
                }),
                icon_tf(fonts, 10.0),
                TextColor(palette::CANDLE),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(in crate::hud) fn spawn_controls(
    commands: &mut Commands,
    panel: Entity,
    selected: Option<ObjectId>,
    orders: &[baylee_client_core::automation::AbilityOrder],
    lang: Lang,
    view: &PlayerView,
    fonts: &UiFonts,
    phone: bool,
) {
    use baylee_client_core::automation::{ability_order, set_ability_order};
    use baylee_engine::choice::StandingAnswer;
    let marked = selected.and_then(|id| view.stack.iter().find(|item| item.id == id));
    let ability = marked
        .or_else(|| view.stack.last())
        .filter(|item| item.controller == view.seat)
        .and_then(|item| match item.stack_item {
            Some(baylee_view::StackItem::Ability { ability, .. }) => ability,
            _ => None,
        });
    // On a phone only the standing answers: the shelf already carries
    // "resolve the stack" (with the marked stop: `Duel::hold_action`), and
    // the hints are a desktop's room. Nothing left, nothing drawn.
    if phone && ability.is_none() && orders.is_empty() {
        return;
    }
    let controls = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                // Under the list on a phone, and the first to give way: the
                // entry is what the panel is for (`fold_the_stack` keeps the
                // list a top row tall).
                flex_shrink: if phone { 1.0 } else { 0.0 },
                min_height: if phone { px(0) } else { Val::Auto },
                max_height: if phone { px(0) } else { Val::Auto },
                overflow: if phone {
                    Overflow::clip()
                } else {
                    Overflow::visible()
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if phone {
        // Folded until `fold_the_stack` has measured that they fit.
        commands
            .entity(controls)
            .insert((StackControls, Visibility::Hidden));
    }
    commands.entity(panel).add_child(controls);
    if !phone {
        let hint = if marked.is_some() {
            Phrase::StackStopHint
        } else {
            Phrase::StackSelectHint
        };
        let text = commands
            .spawn((
                Text::new(hint.text(lang)),
                tf(fonts, 10.0),
                TextColor(palette::MUTED),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(controls).add_child(text);
        let running = view.priority_held;
        // "To the mark" only while the mark is still ahead: on top it has
        // been reached, and the press resolves the stack
        // (`Duel::hold_action`, report 01a2383b).
        let label = if running {
            Phrase::HoldRelease
        } else if crate::duel::mark_ahead(selected, view).is_some() {
            Phrase::StackRunTo
        } else {
            Phrase::StackRun
        };
        let button = control_button(commands, controls, label.text(lang), running, fonts);
        commands.entity(button).insert(StackButton("StackRun"));
        commands
            .entity(button)
            .observe(|mut click: On<PointerClick>, mut duel: ResMut<Duel>| {
                click.propagate(false);
                if let Some(action) = duel.hold_action(false) {
                    duel.submit(action);
                }
            });
    }
    if let Some(ability) = ability {
        let order = ability_order(orders, ability);
        let title = commands
            .spawn((
                Text::new(Phrase::StackAbilityPolicy.text(lang)),
                tf(fonts, 10.0),
                TextColor(palette::MUTED),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(controls).add_child(title);
        let pass = control_button(
            commands,
            controls,
            Phrase::StackAlwaysPass.text(lang),
            order.pass,
            fonts,
        );
        commands.entity(pass).insert(StackButton("StackAlwaysPass"));
        let mark = pass_check(commands, fonts, order.pass);
        commands.entity(pass).insert_children(0, &[mark]);
        commands.entity(pass).observe(
            move |mut click: On<PointerClick>, mut prefs: ResMut<crate::prefs::Prefs>| {
                click.propagate(false);
                let mut order = ability_order(&prefs.all().ability_orders, ability);
                order.pass = !order.pass;
                set_ability_order(&mut prefs.edit().ability_orders, order);
            },
        );
        let choices = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(4),
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(4),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(controls).add_child(choices);
        for (tag, label, answer) in [
            ("StackAsk", Phrase::StackAsk, None),
            (
                "StackAlwaysYes",
                Phrase::StackAlwaysYes,
                Some(StandingAnswer::Yes),
            ),
            (
                "StackAlwaysNo",
                Phrase::StackAlwaysNo,
                Some(StandingAnswer::No),
            ),
        ] {
            let button = control_button(
                commands,
                choices,
                label.text(lang),
                order.answer == answer,
                fonts,
            );
            commands.entity(button).insert(StackButton(tag));
            commands.entity(button).observe(
                move |mut click: On<PointerClick>, mut prefs: ResMut<crate::prefs::Prefs>| {
                    click.propagate(false);
                    let mut order = ability_order(&prefs.all().ability_orders, ability);
                    order.answer = answer;
                    set_ability_order(&mut prefs.edit().ability_orders, order);
                },
            );
        }
        if !phone {
            let hint = commands
                .spawn((
                    Text::new(Phrase::StackPolicyHint.text(lang)),
                    tf(fonts, 10.0),
                    TextColor(palette::MUTED),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(controls).add_child(hint);
        }
    }
    if !orders.is_empty() {
        let reset = control_button(
            commands,
            controls,
            Phrase::StackResetRules.text(lang),
            false,
            fonts,
        );
        commands
            .entity(reset)
            .insert(StackButton("StackResetRules"));
        commands.entity(reset).observe(
            |mut click: On<PointerClick>, mut prefs: ResMut<crate::prefs::Prefs>| {
                click.propagate(false);
                prefs.edit().ability_orders.clear();
            },
        );
    }
}
