//! The sheet's head: what it is, why the order stands as it does, and the
//! quick orders; and the bar it folds to.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use baylee_client_core::triggerorder::Reason;
use baylee_client_core::triggerorder::sheet::Ruled;

/// The line under the title, and whether it is a warning.
fn reason(drawn: &Drawn<'_>, pile: &[ObjectId]) -> (Phrase, bool) {
    let sheet = drawn.sheet;
    if let Some(better) = sheet.gives_away(pile) {
        let phrase = match better {
            Reason::Wins => Phrase::TriggerSortMisses,
            _ => Phrase::TriggerSortLoses,
        };
        return (phrase, true);
    }
    if let Ruled::Held { reason, .. } = sheet.ruled() {
        let phrase = match reason {
            Reason::Wins => Phrase::TriggerSortHeldWin,
            _ => Phrase::TriggerSortHeldLoss,
        };
        return (phrase, false);
    }
    if sheet.is_indifferent() {
        return (Phrase::TriggerSortSame, false);
    }
    (sheet.reason().phrase(), false)
}

/// One end of the head: the ends share its width, so the middle is the
/// middle.
fn end(commands: &mut Commands, look: Look, justify: JustifyContent) -> Entity {
    let end = line(commands, look, 4.0, justify);
    commands
        .entity(end)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = look.px(0);
        });
    end
}

fn clock(commands: &mut Commands, pen: Pen<'_>) -> Entity {
    let cell = say(commands, pen, "", (15.0, palette::CANDLE), true, false);
    commands.entity(cell).insert(TriggerClock);
    cell
}

fn fold_key(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Entity {
    key(
        commands,
        drawn.pen(look),
        look,
        '\u{f06e}',
        TriggerPress::Fold,
        keyed(drawn.lang, Phrase::TriggerSortLook.text(drawn.lang), "X"),
        &Tells::Ready,
    )
}

/// The head of the open sheet.
#[allow(clippy::too_many_lines)] // one bar, read left to right
pub(super) fn spawn_head(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    pile: &[ObjectId],
    rows: usize,
) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let head = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: look.px(6),
                padding: UiRect::axes(look.px(SIDE), look.px(if look.short { 4.0 } else { 10.0 })),
                border: UiRect::bottom(look.px(1)),
                border_radius: BorderRadius::top(look.px(RADIUS - 1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            crate::hud::ledge::log::log_head_ground(),
            BorderColor::all(palette::LOG_GLASS_RULE),
            Pickable::IGNORE,
        ))
        .id();
    let top = line(commands, look, GAP, JustifyContent::Center);
    let left = end(commands, look, JustifyContent::FlexStart);
    let fold = fold_key(commands, drawn, look);
    commands.entity(left).add_child(fold);
    let right = end(commands, look, JustifyContent::FlexEnd);
    let clock = clock(commands, pen);
    let counts = key(
        commands,
        pen,
        look,
        '\u{f080}',
        TriggerPress::Counts,
        {
            let words = Phrase::TriggerStats.text(lang);
            let (name, says) = words.split_once('\n').unwrap_or((words, ""));
            format!("{}\n{says}", keyed(lang, name, "I"))
        },
        if drawn.sheet.desk.counts {
            &Tells::On
        } else {
            &Tells::Ready
        },
    );
    commands.entity(right).add_children(&[clock, counts]);

    let (why, warns) = reason(drawn, pile);
    let ink = if warns {
        palette::DANGER
    } else {
        palette::CANDLE
    };
    let tools = (rows > 1).then(|| spawn_tools(commands, drawn, look, pile));
    if look.short {
        let middle = tools.unwrap_or_else(|| line(commands, look, 4.0, JustifyContent::Center));
        commands.entity(top).add_children(&[left, middle, right]);
        commands.entity(head).add_child(top);
        let why = say(commands, pen, why.text(lang), (12.5, ink), false, true);
        commands
            .entity(why)
            .insert(TextLayout::justify(Justify::Center));
        commands.entity(head).add_child(why);
        return head;
    }
    let middle = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: look.px(2),
                max_width: percent(72),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = say(
        commands,
        pen,
        Phrase::TriggerSortTitle.text(lang),
        (17.0, palette::DOCK_INK),
        true,
        false,
    );
    let why = say(commands, pen, why.text(lang), (13.0, ink), false, true);
    commands
        .entity(why)
        .insert(TextLayout::justify(Justify::Center));
    commands.entity(middle).add_children(&[title, why]);
    commands.entity(top).add_children(&[left, middle, right]);
    commands.entity(head).add_child(top);
    if let Some(tools) = tools {
        commands.entity(head).add_child(tools);
    }
    head
}

/// The mark, the words and the key of a quick order.
const fn told(way: Way) -> (char, Phrase, &'static str) {
    match way {
        Way::Suggested => ('\u{e2ca}', Phrase::TriggerSortSuggestedWay, "Esc"),
        Way::Last => ('\u{f1da}', Phrase::TriggerSortLastWay, "L"),
        Way::Came => ('\u{f01c}', Phrase::TriggerSortCameWay, "C"),
        Way::Reverse => ('\u{f338}', Phrase::GuideReverse, "R"),
        Way::BySource => ('\u{f5fd}', Phrase::TriggerSortBySourceWay, "K"),
        Way::OptionalFirst => ('\u{f059}', Phrase::TriggerSortOptionalWay, "O"),
        Way::TargetsFirst => ('\u{f140}', Phrase::TriggerSortTargetsWay, "T"),
        Way::LifeFirst => ('\u{f004}', Phrase::TriggerSortLifeWay, "H"),
    }
}

/// The quick orders in one row, between undo and redo on one side and the
/// grouping and the keys on the other.
fn spawn_tools(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    pile: &[ObjectId],
) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let sheet = drawn.sheet;
    let tools = line(commands, look, 2.0, JustifyContent::Center);
    let (undo, redo) = sheet.can_undo_redo();
    let ready = |is: bool| if is { Tells::Ready } else { Tells::Dead };
    let undo = key(
        commands,
        pen,
        look,
        '\u{f2ea}',
        TriggerPress::Undo { again: false },
        keyed(lang, Phrase::ShellUndo.text(lang), "Ctrl+Z"),
        &ready(undo),
    );
    let redo = key(
        commands,
        pen,
        look,
        '\u{f2f9}',
        TriggerPress::Undo { again: true },
        keyed(lang, Phrase::TriggerSortRedo.text(lang), "Ctrl+Y"),
        &ready(redo),
    );
    commands.entity(tools).add_children(&[undo, redo]);
    let rule = divider(commands, look);
    commands.entity(tools).add_child(rule);
    for way in sheet.ways() {
        let (glyph, phrase, cap) = told(way);
        // Reversing twice is where one was: it is never "on".
        let on = way != Way::Reverse && sheet.same_order(&sheet.way(way, pile), pile);
        let one = key(
            commands,
            pen,
            look,
            glyph,
            TriggerPress::Way(way),
            keyed(lang, phrase.text(lang), cap),
            if on { &Tells::On } else { &Tells::Ready },
        );
        commands.entity(tools).add_child(one);
    }
    if sheet.can_group() || !look.touch {
        let rule = divider(commands, look);
        commands.entity(tools).add_child(rule);
    }
    if sheet.can_group() {
        let group = key(
            commands,
            pen,
            look,
            '\u{f247}',
            TriggerPress::Group,
            keyed(lang, Phrase::TriggerSortGroup.text(lang), "G"),
            if sheet.desk.grouped {
                &Tells::On
            } else {
                &Tells::Ready
            },
        );
        commands.entity(tools).add_child(group);
    }
    if !look.touch {
        let help = key(
            commands,
            pen,
            look,
            '\u{f11c}',
            TriggerPress::Counts,
            Phrase::TriggerSortKeys.text(lang).to_owned(),
            &Tells::Only,
        );
        commands.entity(tools).add_child(help);
    }
    tools
}

fn divider(commands: &mut Commands, look: Look) -> Entity {
    commands
        .spawn((
            Node {
                width: look.px(1),
                height: look.px(18),
                margin: UiRect::horizontal(look.px(6)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(palette::LOG_GLASS_RULE),
            Pickable::IGNORE,
        ))
        .id()
}

/// The bar the sheet folds to: how many wait, the clock, and the way back.
pub(super) fn spawn_bar(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let bar = line(commands, look, GAP, JustifyContent::SpaceBetween);
    commands
        .entity(bar)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.padding = UiRect::axes(look.px(SIDE), look.px(6));
        });
    let left = end(commands, look, JustifyContent::FlexStart);
    let count = foot::spawn_count(commands, drawn, look);
    commands.entity(left).add_child(count);
    let clock = clock(commands, pen);
    let right = end(commands, look, JustifyContent::FlexEnd);
    let glyph = mark(commands, pen, '\u{f0c9}', 12.0, palette::DOCK_INK);
    let words = say(
        commands,
        pen,
        Phrase::TriggerSortBack.text(lang),
        (13.0, palette::DOCK_INK),
        true,
        false,
    );
    let back = commands
        .spawn((
            TriggerPress::Fold,
            UiButton,
            Node {
                height: look.px(look.key().max(34.0)),
                padding: UiRect::horizontal(look.px(14)),
                column_gap: look.px(8),
                align_items: AlignItems::Center,
                border: UiRect::all(look.px(1)),
                border_radius: btn_radius(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(KEY),
            BorderColor::all(palette::LOG_GLASS_RULE),
            Feel::tinting_to(KEY, KEY_LIT),
            Hint(keyed(lang, Phrase::TriggerSortBack.text(lang), "X")),
        ))
        .add_children(&[glyph, words])
        .id();
    commands.entity(right).add_child(back);
    commands.entity(bar).add_children(&[left, clock, right]);
    bar
}
