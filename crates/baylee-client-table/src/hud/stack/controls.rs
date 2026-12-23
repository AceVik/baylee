//! Stack transport and standing answers. Each action checks the current
//! projection again, since another player may have changed the stack.

#[allow(clippy::wildcard_imports)] // the stack panel shares one drawing vocabulary
use super::*;
use crate::ui_button::UiButton;
use baylee_client_core::recall::{self, Answer, Edit, Kept, Session, Span, Subject};

/// What is remembered of the abilities here: the account's part and this
/// game's.
pub(in crate::hud) type Orders<'a> = (&'a Kept, &'a Session);
const RUN_BUTTON: &str = "StackRun";

fn selected_item(
    view: &PlayerView,
    selected: Option<ObjectId>,
) -> Option<&baylee_view::PublicObject> {
    selected
        .and_then(|id| view.stack.iter().find(|item| item.id == id))
        .or_else(|| view.stack.last())
}

fn policy_target(view: &PlayerView, selected: Option<ObjectId>) -> Option<(ObjectId, Subject)> {
    let item = selected_item(view, selected)?;
    let subject = match item.stack_item? {
        baylee_view::StackItem::Ability {
            token: Some(token), ..
        } => token.into(),
        baylee_view::StackItem::Ability {
            ability: Some(ability),
            ..
        } => Subject::Card(ability),
        _ => return None,
    };
    (item.controller == view.seat).then_some((item.id, subject))
}

/// The words on a panel button, in nominal points.
const LABEL_PT: f32 = 11.5;
/// A caption beside or under the buttons, in nominal points.
const CAPTION_PT: f32 = 11.0;
/// A button's padding either side of its words.
const PAD_X: f32 = 8.0;
/// A button's padding over and under its words.
const PAD_Y: f32 = 3.0;
/// A button's height: one line of its words and the padding, which is what
/// every button here is (the owner, 16.12.2026: the buttons stood 47 px tall
/// with every label broken over two lines, "Immer / passen").
const BUTTON_H: f32 = 26.0;
/// The mark before a label (✓, ▶, ⟳), in the icon face's pixels.
const ICON_PX: f32 = 11.0;
/// The gap between the mark and the words.
const ICON_GAP: f32 = 5.0;
/// How wide the mark stands at most, its gap included.
const ICON_W: f32 = 14.0 + ICON_GAP;
/// The gap between two buttons, across a row and down a column.
const GAP: f32 = 4.0;
/// What the panel holds across: its width less its padding and its border
/// (`spawn_stack_panel`).
pub(super) const INSIDE: f32 = STACK_PANEL_W - 2.0 * 10.0 - 2.0;

/// How wide a button stands for `label`, with its mark or without, at the
/// width [`crate::hud::text_width`] estimates for its words — set bold, the
/// generous side, since the label is the Medium cut.
pub(super) fn button_width(label: &str, mark: bool) -> f32 {
    crate::hud::text_width(label, LABEL_PT, true)
        + 2.0 * PAD_X
        + 2.0
        + if mark { ICON_W } else { 0.0 }
}

/// Whether a row of choices, one of which wears its mark, stands side by
/// side in the panel. Where it does not — French and Spanish set "Always ask"
/// in seventeen letters — the choices stand one under another, each across
/// the panel, rather than two beside one or a label broken over two lines.
pub(super) fn in_a_row(labels: &[&str]) -> bool {
    let words: f32 = labels.iter().map(|label| button_width(label, false)).sum();
    #[allow(clippy::cast_precision_loss)] // a handful of buttons
    let gaps = labels.len().saturating_sub(1) as f32 * GAP;
    words + gaps + ICON_W <= INSIDE
}

/// A row of controls that wraps whole controls onto the next line when they
/// do not fit beside each other: a caption and its button.
fn segment(commands: &mut Commands, parent: Entity) -> Entity {
    let row = commands
        .spawn((
            Node {
                column_gap: px(GAP),
                row_gap: px(GAP),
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

/// How many of the choices stand beside each other: all of them where they
/// fit ([`in_a_row`]), two and two where an even number of them fits so, or
/// one under another.
pub(super) fn columns(labels: &[&str]) -> usize {
    let widest = labels
        .iter()
        .map(|label| button_width(label, true))
        .fold(0.0, f32::max);
    if in_a_row(labels) {
        labels.len()
    } else if labels.len().is_multiple_of(2) && 2.0 * widest + GAP <= INSIDE {
        2
    } else {
        1
    }
}

/// A set of choices for one answer, in its [`columns`].
fn choices(commands: &mut Commands, parent: Entity, labels: &[&str]) -> Entity {
    let columns = columns(labels);
    let row = commands
        .spawn((
            Node {
                // Two and two are equally wide; a single row gives each
                // choice what its words need.
                display: if columns == 2 && labels.len() > 2 {
                    Display::Grid
                } else {
                    Display::Flex
                },
                grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
                flex_direction: if columns == 1 {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                column_gap: px(GAP),
                row_gap: px(GAP),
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
            tf(fonts, CAPTION_PT),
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

/// One of the panel's buttons: its words on one line, never broken (the
/// owner, 16.12.2026: "die Button-Texte sind komisch mit diesem
/// Zeilenumbruch"), a mark before them where it has one, on the panel's
/// glass at the HUD's button radius. Where it stands is the caller's: a row
/// it shares only where every label fits ([`in_a_row`]).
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
                min_height: px(BUTTON_H),
                min_width: px(0),
                flex_grow: 1.0,
                padding: UiRect::axes(px(PAD_X), px(PAD_Y)),
                column_gap: px(ICON_GAP),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: crate::hud::btn_radius(),
                border: UiRect::all(px(1)),
                overflow: Overflow::clip(),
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
                    icon_tf(fonts, ICON_PX),
                    TextColor(palette::CANDLE),
                    Arriving::ink(StackKey::Panel, palette::CANDLE.alpha()),
                    Pickable::IGNORE,
                ));
            }
            // One line, measured as one: a label left to wrap is broken at
            // its longest word in the row's min-content pass, which is what
            // stood every label here on two lines.
            parts.spawn((
                Text::new(label),
                tf(fonts, LABEL_PT),
                TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
                TextColor(palette::INK),
                Arriving::ink(StackKey::Panel, palette::INK.alpha()),
                Node {
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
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
        let words = stop_at(lang, &name);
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
    target: (ObjectId, Subject),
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
        let Some(turn) = duel.view.as_ref().map(|view| view.turn) else {
            return;
        };
        let mut kept = prefs.all().recall.clone();
        if duel.recall.session.edit(&mut kept, turn, target.1, edit) {
            prefs.edit().recall = kept;
        }
    }
}

/// The standing answers to a card ability's question, in the order they
/// stand: its tag for `/state.buttons`, its words, the answer.
const ANSWERS: [(&str, Phrase, Option<Answer>); 3] = [
    ("StackAsk", Phrase::StackAsk, None),
    ("StackAlwaysYes", Phrase::StackAlwaysYes, Some(Answer::Yes)),
    ("StackAlwaysNo", Phrase::StackAlwaysNo, Some(Answer::No)),
];

/// How long it holds: its tag for `/state.buttons` and the span.
const SPANS: [(&str, Span); 4] = [
    ("StackForTurn", Span::Turn),
    ("StackForGame", Span::Game),
    ("StackForDeck", Span::Deck),
    ("StackRemember", Span::Always),
];

/// "Stop before {card}", the card's name cut to what the button holds
/// beside its mark: a name is one thing and its head still names the card,
/// where a label run past the panel would be cut by the button's edge — in
/// Japanese and Korean the verb after the name. Cut by the width
/// [`crate::hud::text_width`] sets it at, so a name in a CJK script, whose
/// letters stand a whole em wide, is cut as early as it has to be.
pub(super) fn stop_at(lang: Lang, name: &str) -> String {
    let frame = Phrase::StackStopAt.fill(lang, &[""]);
    let room = INSIDE - button_width(&frame, true);
    let wide = |text: &str| crate::hud::text_width(text, LABEL_PT, true);
    if wide(name) <= room {
        return Phrase::StackStopAt.fill(lang, &[name]);
    }
    let mut kept = String::new();
    for letter in name.chars() {
        kept.push(letter);
        if wide(&kept) + wide("…") > room {
            kept.pop();
            break;
        }
    }
    kept.push('…');
    Phrase::StackStopAt.fill(lang, &[&kept])
}

#[allow(clippy::too_many_arguments)] // one ability's row and its drawing context
fn policy(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    lang: Lang,
    (kept, session): Orders<'_>,
    target: (ObjectId, Subject),
    turn: u32,
    phone: bool,
) {
    let order = session.shown(kept, turn, target.1);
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

    // A remembered target is neither yes nor no: it stands as the third of
    // the three, and "ask" is what takes it back.
    let targets = recall::asks_for_target(target.1);
    let aimed = matches!(order.answer, Some(Answer::Aim(_)));
    let offered: Vec<_> = ANSWERS
        .into_iter()
        .map(|(tag, label, answer)| match answer {
            Some(Answer::Yes) if targets => (
                "StackSameTarget",
                Phrase::RecallSameTarget,
                order.answer.filter(|_| aimed),
            ),
            _ => (tag, label, answer),
        })
        .filter(|(tag, ..)| aimed || *tag != "StackSameTarget")
        .collect();
    let answers: Vec<&str> = offered
        .iter()
        .map(|(_, label, _)| label.text(lang))
        .collect();
    let row = choices(commands, parent, &answers);
    for (tag, label, answer) in offered {
        let active = order.answer == answer;
        let choice = button(
            commands,
            row,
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

    let lasting = !matches!(order.answer, Some(Answer::Aim(aim)) if !aim.lasts());
    let offered: Vec<_> = SPANS
        .into_iter()
        .filter(|(_, span)| lasting || !span.lasts())
        .filter(|(_, span)| *span != Span::Deck || session.deck.is_some())
        .map(|(tag, span)| (tag, recall::words::span(span), span))
        .collect();
    let spans: Vec<&str> = offered
        .iter()
        .map(|(_, label, _)| label.text(lang))
        .collect();
    let row = choices(commands, parent, &spans);
    for (tag, label, span) in offered {
        let active = span == order.span;
        let choice = button(
            commands,
            row,
            fonts,
            tag,
            label.text(lang),
            active.then_some(glyph::CHECK),
            active,
        );
        commands
            .entity(choice)
            .observe(set_policy(target, Edit::Span(span)));
    }
    if !phone {
        caption(commands, parent, fonts, Phrase::RecallHow.text(lang));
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
    let has_orders = !orders.1.is_empty(orders.0);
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
        policy(
            commands, controls, fonts, lang, orders, target, view.turn, phone,
        );
    }
    if has_orders {
        // One list for all of it: seen, changed and forgotten there.
        let list = button(
            commands,
            controls,
            fonts,
            "RecallTitle",
            Phrase::RecallTitle.text(lang),
            Some(glyph::BOOKMARK),
            false,
        );
        commands.entity(list).insert(crate::hud::MenuButton {
            action: crate::hud::MenuAction::Remembered,
        });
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

    /// The owner, 16.12.2026: the stack's buttons were too large and their
    /// words broke over two lines. In every language the client speaks, a
    /// button's words stand on one line inside the panel with its mark
    /// beside them: a button alone across the panel fits it; a row of
    /// choices stands side by side only where all of them fit, else two and
    /// two or one under another, each fitting; and "Stop before" cuts the
    /// longest name in the pool to what fits.
    #[test]
    fn every_label_stands_on_one_line_in_every_language() {
        let fits = |lang: Lang, label: &str| {
            let width = button_width(label, true);
            assert!(
                width <= INSIDE,
                "{lang:?} {label:?} sets {width:.1} and the panel holds {INSIDE:.1}"
            );
        };
        let mut stacked = 0;
        for lang in Lang::ALL {
            for alone in [
                Phrase::StackRun,
                Phrase::StackRunTo,
                Phrase::HoldRelease,
                Phrase::RecallTitle,
                Phrase::StackAlwaysPass,
            ] {
                fits(lang, alone.text(lang));
            }
            let answers = ANSWERS.map(|(_, label, _)| label.text(lang));
            let spans = SPANS.map(|(_, span)| recall::words::span(span).text(lang));
            for row in [&answers[..], &spans[..]] {
                if columns(row) == 1 {
                    stacked += 1;
                    for label in row {
                        fits(lang, label);
                    }
                }
            }
            let stop = stop_at(lang, "Okina, Temple to the Grandfathers");
            fits(lang, &stop);
            assert!(
                stop.contains("Okina"),
                "{lang:?}: the cut name still names its card: {stop:?}"
            );
            // A name in a CJK script stands an em a letter: cut by width,
            // the verb after it in Japanese and Korean still stands.
            let stop = stop_at(lang, "大いなる創造者、カーン、そして無限の連鎖の鍛冶");
            fits(lang, &stop);
            assert!(stop.contains("大いなる"), "{lang:?}: {stop:?}");
        }
        let short = stop_at(Lang::De, "Elfischer Visionär");
        assert_eq!(
            short,
            Phrase::StackStopAt.fill(Lang::De, &["Elfischer Visionär"])
        );
        assert!(
            stacked > 0,
            "no language stood a row of choices in a column: the fallback is untested"
        );
        assert!(in_a_row(&ANSWERS.map(|(_, label, _)| label.text(Lang::De))));
        assert!(in_a_row(&ANSWERS.map(|(_, label, _)| label.text(Lang::En))));
        // Four durations stand two and two, not as four bars.
        for lang in [Lang::De, Lang::En] {
            let spans = SPANS.map(|(_, span)| recall::words::span(span).text(lang));
            assert_eq!(columns(&spans), 2, "{lang:?}");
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
        let ability = baylee_core::ids::AbilityRef::new(baylee_core::ids::CardIndex::new(5), 1);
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
        assert_eq!(
            policy_target(&view, Some(mine)),
            Some((mine, ability.into()))
        );
        view.stack[0].stack_item = Some(baylee_view::StackItem::Spell);
        assert_eq!(policy_target(&view, Some(mine)), None);
    }
}
