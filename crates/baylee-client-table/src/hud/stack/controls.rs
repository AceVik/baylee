//! Stack transport and standing answers. Each action checks the current
//! projection again, since another player may have changed the stack.

#[allow(clippy::wildcard_imports)] // the stack panel shares one drawing vocabulary
use super::*;
use crate::ui_button::UiButton;
use baylee_client_core::automation::{
    AbilityOrder, set_ability_order,
    stack::{Edit, GameOrders},
};
use baylee_core::ids::AbilityRef;
use baylee_engine::choice::StandingAnswer;

pub(in crate::hud) type Orders<'a> = (&'a [AbilityOrder], &'a GameOrders);
const RUN_BUTTON: &str = "StackRun";

fn selected_item(
    view: &PlayerView,
    selected: Option<ObjectId>,
) -> Option<&baylee_view::PublicObject> {
    selected
        .and_then(|id| view.stack.iter().find(|item| item.id == id))
        .or_else(|| view.stack.last())
}

fn policy_target(view: &PlayerView, selected: Option<ObjectId>) -> Option<(ObjectId, AbilityRef)> {
    let item = selected_item(view, selected)?;
    let baylee_view::StackItem::Ability {
        ability: Some(ability),
        ..
    } = item.stack_item?
    else {
        return None;
    };
    (item.controller == view.seat).then_some((item.id, ability))
}

fn segment(commands: &mut Commands, parent: Entity) -> Entity {
    let row = commands
        .spawn((
            Node {
                column_gap: px(4),
                row_gap: px(4),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(row);
    row
}

fn caption(commands: &mut Commands, parent: Entity, fonts: &UiFonts, words: &str) {
    let line = commands
        .spawn((
            Text::new(words),
            tf(fonts, 11.0),
            TextColor(palette::MUTED),
            Arriving::ink(StackKey::Panel, palette::MUTED.alpha()),
            Node {
                min_width: px(0),
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(line);
}

fn button(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    tag: &'static str,
    label: &str,
    icon: Option<char>,
    active: bool,
) -> Entity {
    let fill = if active {
        palette::CANDLE_WASH_LIT
    } else {
        palette::PANEL_LIT
    };
    let edge = if active {
        palette::CANDLE
    } else {
        palette::LOG_GLASS_RULE
    };
    let button = commands
        .spawn((
            UiButton,
            StackButton(tag),
            Node {
                min_height: px(28),
                min_width: px(0),
                flex_grow: 1.0,
                padding: UiRect::axes(px(6), px(4)),
                column_gap: px(5),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(8)),
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor(fill),
            Feel::tinting_to(
                fill,
                if active {
                    palette::CANDLE_WASH
                } else {
                    palette::PANEL_HOT
                },
            ),
            BorderColor::all(edge),
        ))
        .with_children(|parts| {
            if let Some(icon) = icon {
                parts.spawn((
                    Text::new(icon.to_string()),
                    icon_tf(fonts, 11.0),
                    TextColor(palette::CANDLE),
                    Arriving::ink(StackKey::Panel, palette::CANDLE.alpha()),
                    Pickable::IGNORE,
                ));
            }
            let mut words = parts.spawn((
                Text::new(label),
                tf(fonts, 11.5),
                TextColor(palette::INK),
                Arriving::ink(StackKey::Panel, palette::INK.alpha()),
                Node {
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            // Only the desktop has this full-width control. Measure the
            // icon and label as one line instead of wrapping to the
            // longest word during the flex container's min-content pass.
            if tag == RUN_BUTTON {
                words.insert(TextLayout::linebreak(bevy::text::LineBreak::NoWrap));
            }
        })
        .id();
    commands.entity(parent).add_child(button);
    button
}

/// Keep the indicated boundary stable from drawing to click. In particular
/// a stale "to here" must never turn into "through the whole stack".
fn run_if_current(
    duel: &mut Duel,
    top: Option<ObjectId>,
    boundary: Option<ObjectId>,
    running: bool,
) {
    let Some(view) = &duel.view else { return };
    if duel.watching
        || view.priority_held != running
        || (!running
            && (view.stack.last().map(|item| item.id) != top
                || crate::duel::mark_ahead(duel.stack_selected, view) != boundary))
    {
        return;
    }
    if let Some(action) = duel.hold_action(false) {
        duel.submit(action);
    }
}

fn transport(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    lang: Lang,
    view: &PlayerView,
    selected: Option<ObjectId>,
    texts: &crate::cardtext::CardTexts,
) {
    let running = view.priority_held;
    let top = view.stack.last().map(|item| item.id);
    let boundary = crate::duel::mark_ahead(selected, view);
    let (label, glyph) = if running {
        (Phrase::HoldRelease, glyph::HAND)
    } else if boundary.is_some() {
        (Phrase::StackRunTo, glyph::BULLSEYE)
    } else {
        (Phrase::StackRun, glyph::PLAY)
    };
    let run = button(
        commands,
        parent,
        fonts,
        RUN_BUTTON,
        label.text(lang),
        Some(glyph),
        running || boundary.is_some(),
    );
    commands
        .entity(run)
        .observe(move |mut click: On<PointerClick>, mut duel: ResMut<Duel>| {
            click.propagate(false);
            run_if_current(&mut duel, top, boundary, running);
        });
    if let Some(mark) = boundary.and_then(|id| view.object(id)) {
        let name = crate::face::name_of(mark, view, texts);
        let words = Phrase::StackStopAt.fill(lang, &[&name]);
        let clear = button(
            commands,
            parent,
            fonts,
            "StackClearMark",
            &words,
            Some(glyph::CLOSE),
            false,
        );
        commands
            .entity(clear)
            .insert(crate::hud::Hint(Phrase::StackStopHint.text(lang).into()))
            .observe(move |mut click: On<PointerClick>, mut duel: ResMut<Duel>| {
                click.propagate(false);
                if duel.stack_selected == boundary && !duel.watching {
                    if duel.view.as_ref().is_some_and(|view| view.priority_held)
                        && let Some(release) = duel.hold_action(false)
                    {
                        duel.submit(release);
                    }
                    // Clearing the mark cannot undo the manual priority
                    // stop requested by releasing an active hold.
                    duel.stack_selected = None;
                }
            });
    } else if !running {
        caption(commands, parent, fonts, Phrase::StackSelectHint.text(lang));
    }
}

fn set_policy(
    target: (ObjectId, AbilityRef),
    edit: Edit,
) -> impl Fn(On<PointerClick>, ResMut<Duel>, ResMut<crate::prefs::Prefs>) {
    move |mut click: On<PointerClick>,
          mut duel: ResMut<Duel>,
          mut prefs: ResMut<crate::prefs::Prefs>| {
        click.propagate(false);
        if duel.watching
            || duel
                .view
                .as_ref()
                .and_then(|view| policy_target(view, duel.stack_selected))
                != Some(target)
        {
            return;
        }
        if let Some(update) = duel
            .game_orders
            .edit(&prefs.all().ability_orders, target.1, edit)
        {
            set_ability_order(&mut prefs.edit().ability_orders, update);
        }
    }
}

fn policy(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    lang: Lang,
    (saved, game): Orders<'_>,
    target: (ObjectId, AbilityRef),
    phone: bool,
) {
    let (order, remember) = game.current(saved, target.1);
    let heading = segment(commands, parent);
    caption(
        commands,
        heading,
        fonts,
        Phrase::StackAbilityPolicy.text(lang),
    );
    let pass = button(
        commands,
        heading,
        fonts,
        "StackAlwaysPass",
        Phrase::StackAlwaysPass.text(lang),
        order.pass.then_some(glyph::CHECK),
        order.pass,
    );
    commands
        .entity(pass)
        .observe(set_policy(target, Edit::TogglePass));

    let choices = segment(commands, parent);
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
        let active = order.answer == answer;
        let choice = button(
            commands,
            choices,
            fonts,
            tag,
            label.text(lang),
            active.then_some(glyph::CHECK),
            active,
        );
        commands
            .entity(choice)
            .observe(set_policy(target, Edit::Answer(answer)));
    }

    let duration = segment(commands, parent);
    for (tag, label, persist) in [
        ("StackForGame", Phrase::StackForGame, false),
        ("StackRemember", Phrase::StackRemember, true),
    ] {
        let active = persist == remember;
        let choice = button(
            commands,
            duration,
            fonts,
            tag,
            label.text(lang),
            active.then_some(glyph::CHECK),
            active,
        );
        commands
            .entity(choice)
            .observe(set_policy(target, Edit::Remember(persist)));
    }
    if !phone {
        caption(commands, parent, fonts, Phrase::StackPolicyHint.text(lang));
    }
}

#[allow(clippy::too_many_arguments)] // stack panel and its drawing context
pub(in crate::hud) fn spawn_controls(
    commands: &mut Commands,
    panel: Entity,
    selected: Option<ObjectId>,
    orders: Orders<'_>,
    lang: Lang,
    view: &PlayerView,
    fonts: &UiFonts,
    phone: bool,
    texts: &crate::cardtext::CardTexts,
) {
    let target = policy_target(view, selected);
    let has_orders = orders.1.active(orders.0).next().is_some();
    // The shelf already offers the same run-to-boundary action on a phone.
    if phone && target.is_none() && !has_orders {
        return;
    }
    let controls = commands
        .spawn((
            StackControls,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                flex_shrink: if phone { 1.0 } else { 0.0 },
                min_height: if phone { px(0) } else { Val::Auto },
                max_height: if phone { px(0) } else { Val::Auto },
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if phone {
        commands.entity(controls).insert(Visibility::Hidden);
    }
    commands.entity(panel).add_child(controls);
    if !phone {
        transport(commands, controls, fonts, lang, view, selected, texts);
    }
    if let Some(target) = target {
        policy(commands, controls, fonts, lang, orders, target, phone);
    }
    if has_orders {
        let reset = button(
            commands,
            controls,
            fonts,
            "StackResetRules",
            Phrase::StackResetRules.text(lang),
            Some(glyph::REFRESH),
            false,
        );
        commands.entity(reset).observe(
            |mut click: On<PointerClick>,
             mut duel: ResMut<Duel>,
             mut prefs: ResMut<crate::prefs::Prefs>| {
                click.propagate(false);
                if !duel.watching {
                    duel.game_orders = GameOrders::default();
                    if !prefs.all().ability_orders.is_empty() {
                        prefs.edit().ability_orders.clear();
                    }
                }
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_engine::choice::{PlayerAction, PriorityHold};

    fn two_items() -> Duel {
        let stack = vec![token(2, 0, "A", 0, 0), token(3, 1, "B", 0, 0)];
        Duel {
            view: Some(ViewBuilder::new(2).with_stack(stack).build()),
            ..default()
        }
    }

    #[test]
    fn stack_controls_never_run_past_a_stale_mark_or_new_response() {
        let mut duel = two_items();
        let mark = duel.view.as_ref().unwrap().stack[0].id;
        let top = duel.view.as_ref().unwrap().stack[1].id;
        run_if_current(&mut duel, Some(top), Some(mark), false);
        run_if_current(&mut duel, Some(mark), None, false);
        duel.stack_selected = Some(mark);
        run_if_current(&mut duel, Some(top), None, false);
        assert!(duel.outbox().is_empty());
        run_if_current(&mut duel, Some(top), Some(mark), false);
        assert_eq!(
            duel.take_outbox(),
            [PlayerAction::SetPriorityHold(
                PriorityHold::UntilTopOfStack { object: mark }
            )],
        );
        duel.view.as_mut().unwrap().priority_held = true;
        run_if_current(&mut duel, Some(top), Some(mark), false);
        assert!(duel.outbox().is_empty(), "a second press cannot release");
        run_if_current(&mut duel, Some(mark), None, true);
        assert_eq!(
            duel.take_outbox(),
            [PlayerAction::SetPriorityHold(PriorityHold::Always)]
        );
        assert!(duel.stack_stop_requested);
    }

    #[test]
    fn stack_controls_only_offer_the_selected_seats_own_ability() {
        let mut view = two_items().view.unwrap();
        let ability = AbilityRef::new(baylee_core::ids::CardIndex::new(5), 1);
        for item in &mut view.stack {
            item.stack_item = Some(baylee_view::StackItem::Ability {
                source: ObjectId::new(7, 0),
                ability: Some(ability),
                rules: None,
                token: None,
                text: None,
            });
        }
        let mine = view.stack[0].id;
        assert_eq!(policy_target(&view, None), None);
        assert_eq!(policy_target(&view, Some(mine)), Some((mine, ability)));
        view.stack[0].stack_item = Some(baylee_view::StackItem::Spell);
        assert_eq!(policy_target(&view, Some(mine)), None);
    }
}
