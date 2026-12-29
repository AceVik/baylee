//! The sheet's head: what it is, why the order stands as it does, and the
//! quick orders; and the bar it folds to.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use baylee_client_core::triggerorder::Reason;
use baylee_client_core::triggerorder::sheet::{Pressing, Ruled};

/// Why the order stands as it does: a mark, a line, and the ink of both.
struct Why {
    mark: Mark,
    says: String,
    ink: Color,
    /// It is a warning, which nothing takes the place of.
    warns: bool,
}

/// What stands before the line.
#[derive(Clone, Copy)]
enum Mark {
    /// Out of the icon font.
    Icon(char),
    /// Out of the writing's own.
    Sign(&'static str),
}

/// The line under the title.
fn reason(drawn: &Drawn<'_>, pile: &[ObjectId]) -> Why {
    let sheet = drawn.sheet;
    let calm = |mark, says: &str| Why {
        mark,
        says: says.to_owned(),
        ink: SOFT,
        warns: false,
    };
    // Only what is known to the end is said for certain.
    let certain = sheet.is_certain();
    if let Some(better) = sheet.gives_away(pile) {
        let phrase = match (better, certain) {
            (Reason::Wins, true) => Phrase::TriggerSortMisses,
            (Reason::Wins, false) => Phrase::TriggerSortMayMiss,
            (_, true) => Phrase::TriggerSortLoses,
            (_, false) => Phrase::TriggerSortMayLose,
        };
        return Why {
            mark: Mark::Icon('\u{f071}'),
            says: phrase.text(drawn.lang).to_owned(),
            ink: RED,
            warns: true,
        };
    }
    if let Some(who) = sheet.for_another() {
        let who = outlook::name_of(drawn, who);
        return calm(
            Mark::Icon('\u{f007}'),
            &Phrase::TriggerForAnother.fill(drawn.lang, &[&who]),
        );
    }
    if let Ruled::Held { reason, .. } = sheet.ruled() {
        let phrase = match reason {
            Some(Reason::Wins) if certain => Phrase::TriggerSortHeldWin,
            Some(_) if certain => Phrase::TriggerSortHeldLoss,
            _ => Phrase::TriggerSortHeldDoubt,
        };
        return calm(Mark::Icon('\u{f06a}'), phrase.text(drawn.lang));
    }
    if sheet.offers_a_rule() {
        let (glyph, name, _) = foot::told(Reach::Game);
        return calm(
            Mark::Icon(glyph),
            &Phrase::TriggerSortOffer.fill(
                drawn.lang,
                &[&sheet.sorted_by_hand().to_string(), name.text(drawn.lang)],
            ),
        );
    }
    if sheet.is_indifferent() {
        return calm(Mark::Sign("="), Phrase::TriggerSortSame.text(drawn.lang));
    }
    if let Some((times, of)) = sheet.quoted() {
        return calm(
            Mark::Icon('\u{f1da}'),
            &Phrase::TriggerSortQuoted.fill(drawn.lang, &[&times.to_string(), &of.to_string()]),
        );
    }
    let says = match sheet.reason() {
        Reason::Wins if !certain => Phrase::TriggerOrderMayWin,
        Reason::Survives if !certain => Phrase::TriggerOrderMaySurvive,
        reason => reason.phrase(),
    };
    let says = says.text(drawn.lang);
    match sheet.reason() {
        Reason::Wins => Why {
            ink: palette::CANDLE,
            ..calm(Mark::Icon('\u{f091}'), says)
        },
        Reason::Survives => calm(Mark::Icon('\u{f3ed}'), says),
        Reason::Remembered => calm(Mark::Icon('\u{f02e}'), says),
        Reason::NoOpinion => calm(Mark::Sign("\u{2248}"), says),
        _ => calm(Mark::Icon('\u{e2ca}'), says),
    }
}

/// The line that says why, which names a tool while one is pointed at. A
/// warning stays, and the tool's name stands under the head
/// ([`TriggerToolTip`]).
#[derive(Component)]
pub struct TriggerWhy {
    rest: String,
    ink: Color,
    warns: bool,
}

/// The mark before it, which steps aside for a tool's name.
#[derive(Component)]
pub struct TriggerWhyMark;

/// A tool of the head, by its name and its key.
#[derive(Component)]
pub struct TriggerTool(String);

/// The name of the tool pointed at, where the line over it holds a warning.
#[derive(Component)]
pub struct TriggerToolTip;

fn spawn_why(commands: &mut Commands, pen: Pen<'_>, look: Look, why: Why) -> Entity {
    let line = line(commands, look, 7.0, JustifyContent::Center);
    // As high with a tool's name in it as with a sentence and its mark.
    commands
        .entity(line)
        .entry::<Node>()
        .and_modify(move |mut node| node.min_height = look.px(20));
    let size = if look.short { 12.5 } else { 13.0 };
    let mark = match why.mark {
        Mark::Icon(glyph) => mark(commands, pen, glyph, size * 0.86, why.ink),
        Mark::Sign(sign) => say(commands, pen, sign, (size + 2.0, why.ink), true, false),
    };
    commands
        .entity(mark)
        .insert(TriggerWhyMark)
        .entry::<Node>()
        .and_modify(|mut node| node.flex_shrink = 0.0);
    let words = say(commands, pen, &why.says, (size, why.ink), false, true);
    commands.entity(words).insert((
        TextLayout::justify(if look.short {
            Justify::Left
        } else {
            Justify::Center
        }),
        TriggerWhy {
            rest: why.says,
            ink: why.ink,
            warns: why.warns,
        },
    ));
    commands.entity(line).add_children(&[mark, words]);
    line
}

/// How long the line takes from what it says to a tool's name.
const TURNS: f32 = 0.08;

/// Says the name of the tool under the pointer where the sheet says why, and
/// says why again once it is left. In place: a head drawn anew would take
/// each button's warmth with it.
#[allow(clippy::type_complexity)] // the head's three parts
pub fn name_the_tool(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    tools: Query<(&TriggerTool, &bevy::picking::hover::Hovered)>,
    mut lines: Query<(&TriggerWhy, &mut Text, &mut TextColor), Without<TriggerToolTip>>,
    mut marks: Query<&mut Node, With<TriggerWhyMark>>,
    mut tips: Query<(&mut Visibility, &Children), With<TriggerToolTip>>,
    mut words: Query<&mut Text, Without<TriggerWhy>>,
) {
    let still = prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
    let named = tools
        .iter()
        .find(|(_, over)| over.0)
        .map(|(tool, _)| tool.0.as_str());
    for (why, mut text, mut ink) in &mut lines {
        let named = named.filter(|_| !why.warns);
        let says = named.unwrap_or(&why.rest);
        let full = if named.is_some() {
            Color::WHITE
        } else {
            why.ink
        };
        if text.0 != says {
            says.clone_into(&mut text.0);
            ink.0 = full.with_alpha(if still { full.alpha() } else { 0.0 });
        }
        if ink.0 != full {
            let alpha = if still {
                full.alpha()
            } else {
                (ink.0.alpha() + time.delta_secs() / TURNS).min(full.alpha())
            };
            ink.0 = full.with_alpha(alpha);
        }
        for mut mark in &mut marks {
            let want = if named.is_some() {
                Display::None
            } else {
                Display::Flex
            };
            if mark.display != want {
                mark.display = want;
            }
        }
        for (mut shown, children) in &mut tips {
            let tip = tools
                .iter()
                .find(|(_, over)| over.0 && why.warns)
                .map(|(tool, _)| tool.0.as_str());
            let want = if tip.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *shown != want {
                *shown = want;
            }
            if let Some(tip) = tip
                && let Some(mut text) = children.first().and_then(|c| words.get_mut(*c).ok())
                && text.0 != tip
            {
                tip.clone_into(&mut text.0);
            }
        }
    }
}

/// The small plate under the head that names a tool while a warning stands.
fn spawn_tool_tip(commands: &mut Commands, pen: Pen<'_>, look: Look) -> Entity {
    let words = say(commands, pen, "", (12.0, palette::DOCK_INK), false, false);
    let plate = commands
        .spawn((
            TriggerToolTip,
            Node {
                padding: UiRect::axes(look.px(10), look.px(4)),
                border: UiRect::all(look.px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND),
            BorderColor::all(EDGE),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .add_child(words)
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(100),
                margin: UiRect::top(look.px(4)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            ZIndex(5),
            Pickable::IGNORE,
        ))
        .add_child(plate)
        .id()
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

/// The time left, and with it what happens once it has run out: beside it, or
/// `under` it where it shares its line. [`tell_the_time`] writes both.
fn clock(commands: &mut Commands, drawn: &Drawn<'_>, look: Look, under: bool) -> Entity {
    let pen = drawn.pen(look);
    let cell = say(commands, pen, "", (15.0, palette::CANDLE), true, false);
    commands.entity(cell).insert(TriggerClock);
    let words = if under { 11.0 } else { 12.5 };
    let then = [0, 1].map(|line| {
        let then = say(commands, pen, "", (words, SOFT), false, false);
        commands
            .entity(then)
            .insert(TriggerAtZero(drawn.lang, line));
        then
    });
    let says = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&then)
        .id();
    commands
        .spawn((
            TriggerClockLine { under },
            Node {
                flex_direction: if under {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: if under {
                    AlignItems::FlexEnd
                } else {
                    AlignItems::Baseline
                },
                column_gap: look.px(6),
                margin: UiRect::right(look.px(6)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[cell, says])
        .id()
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
    let clock = clock(commands, drawn, look, look.short || rows <= 1);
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
        if drawn.sheet.desk.page == Page::Counts {
            &Tells::On
        } else {
            &Tells::Ready
        },
    );
    commands.entity(right).add_child(counts);

    let why = reason(drawn, pile);
    let warns = why.warns;
    let why = spawn_why(commands, pen, look, why);
    let tools = (rows > 1).then(|| spawn_tools(commands, drawn, look, pile));
    if look.short {
        // One line: a low window has none to spare. The ends are as wide as
        // their keys, and the line in between has the rest.
        for end in [left, right] {
            commands.entity(end).entry::<Node>().and_modify(|mut node| {
                node.flex_grow = 0.0;
                node.flex_basis = Val::Auto;
            });
        }
        commands.entity(why).entry::<Node>().and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = px(0);
            node.justify_content = JustifyContent::FlexStart;
        });
        commands.entity(right).insert_child(0, clock);
        commands.entity(top).add_children(&[left, why]);
        if let Some(tools) = tools {
            commands.entity(top).add_child(tools);
        }
        commands.entity(top).add_child(right);
        commands.entity(head).add_child(top);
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
    commands.entity(middle).add_children(&[title, why]);
    commands.entity(top).add_children(&[left, middle, right]);
    commands.entity(head).add_child(top);
    if let Some(tools) = tools {
        // The clock at the end of the tools' line: the one over it is the
        // reason's, which may need its whole width.
        let under = line(commands, look, GAP, JustifyContent::Center);
        let before = end(commands, look, JustifyContent::FlexStart);
        let after = end(commands, look, JustifyContent::FlexEnd);
        // As high as the tools: two lines beside the clock stand out of it
        // above and below, and the head stays as it is.
        commands
            .entity(after)
            .add_child(clock)
            .entry::<Node>()
            .and_modify(move |mut node| node.height = look.px(look.key()));
        commands.entity(under).add_children(&[before, tools, after]);
        commands.entity(head).add_child(under);
    } else {
        commands.entity(right).insert_child(0, clock);
    }
    if warns {
        let tip = spawn_tool_tip(commands, pen, look);
        commands.entity(head).insert(ZIndex(5)).add_child(tip);
    }
    head
}

/// A tool of the head. Under a pointer the head's own line names it; a finger
/// asks for its tooltip as everywhere.
fn tool(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    glyph: char,
    control: TriggerPress,
    (name, cap): (Phrase, &str),
    tells: &Tells,
) -> Entity {
    let name = keyed(drawn.lang, name.text(drawn.lang), cap);
    let one = key(
        commands,
        drawn.pen(look),
        look,
        glyph,
        control,
        name.clone(),
        tells,
    );
    if !look.touch {
        commands
            .entity(one)
            .remove::<Hint>()
            .insert((TriggerTool(name), bevy::picking::hover::Hovered::default()));
    }
    one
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
    let sheet = drawn.sheet;
    let tools = line(commands, look, 2.0, JustifyContent::Center);
    commands
        .entity(tools)
        .entry::<Node>()
        .and_modify(|mut node| node.flex_shrink = 0.0);
    let (undo, redo) = sheet.can_undo_redo();
    let ready = |is: bool| if is { Tells::Ready } else { Tells::Dead };
    let undo = tool(
        commands,
        drawn,
        look,
        '\u{f2ea}',
        TriggerPress::Undo { again: false },
        (Phrase::ShellUndo, "Ctrl+Z"),
        &ready(undo),
    );
    let redo = tool(
        commands,
        drawn,
        look,
        '\u{f2f9}',
        TriggerPress::Undo { again: true },
        (Phrase::TriggerSortRedo, "Ctrl+Y"),
        &ready(redo),
    );
    commands.entity(tools).add_children(&[undo, redo]);
    let rule = divider(commands, look);
    commands.entity(tools).add_child(rule);
    for way in sheet.ways() {
        let (glyph, phrase, cap) = told(way);
        // One thing can be on: that the order is the suggestion. The others
        // do something and stand for nothing.
        let on = way == Way::Suggested && sheet.same_order(sheet.suggested(), pile);
        let one = tool(
            commands,
            drawn,
            look,
            glyph,
            TriggerPress::Way(way),
            (phrase, cap),
            if on { &Tells::On } else { &Tells::Ready },
        );
        commands.entity(tools).add_child(one);
    }
    if sheet.can_group() || !look.touch {
        let rule = divider(commands, look);
        commands.entity(tools).add_child(rule);
    }
    if sheet.can_group() {
        let group = tool(
            commands,
            drawn,
            look,
            '\u{f247}',
            TriggerPress::Group,
            (Phrase::TriggerSortGroup, "G"),
            if sheet.desk.grouped {
                &Tells::On
            } else {
                &Tells::Ready
            },
        );
        commands.entity(tools).add_child(group);
    }
    if !look.touch {
        let name = Phrase::TriggerSortKeys.text(drawn.lang);
        let name = name.lines().next().unwrap_or_default().to_owned();
        let help = key(
            commands,
            drawn.pen(look),
            look,
            '\u{f11c}',
            TriggerPress::Keys,
            name.clone(),
            if sheet.desk.page == Page::Keys {
                &Tells::On
            } else {
                &Tells::Ready
            },
        );
        commands
            .entity(help)
            .remove::<Hint>()
            .insert((TriggerTool(name), bevy::picking::hover::Hovered::default()));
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

/// The bar the sheet folds to: how many wait, what the order leads to, the
/// clock, the way back, and the button that sends it.
pub(super) fn spawn_bar(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    pile: &[ObjectId],
    outlook: &outlook::Outlook,
) -> Entity {
    let pen = drawn.pen(look);
    let bar = line(commands, look, GAP, JustifyContent::SpaceBetween);
    commands
        .entity(bar)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.padding = UiRect::axes(look.px(SIDE), look.px(6));
            // Where one line has no room, the clock and the buttons take a
            // second: nothing is written over anything.
            node.flex_wrap = FlexWrap::Wrap;
            node.row_gap = look.px(4);
        });
    let left = end(commands, look, JustifyContent::FlexStart);
    let count = foot::spawn_count(commands, drawn, look);
    let total = outlook::spawn_total(commands, drawn, look, outlook);
    commands
        .entity(left)
        .add_children(&[count, total])
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.column_gap = look.px(16);
            node.flex_basis = Val::Auto;
        });
    for whole in [left, count, total] {
        commands
            .entity(whole)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_shrink = 0.0);
    }
    let right = line(commands, look, 8.0, JustifyContent::FlexEnd);
    let clock = clock(commands, drawn, look, true);
    let back = key(
        commands,
        pen,
        look,
        '\u{f0ca}',
        TriggerPress::Fold,
        keyed(drawn.lang, Phrase::TriggerSortBack.text(drawn.lang), "X"),
        &Tells::Ready,
    );
    commands.entity(right).add_children(&[clock, back]);
    if matches!(drawn.sheet.pressing(pile), Pressing::Takes(_)) {
        let anyway = foot::spawn_anyway(commands, drawn, look, true);
        commands.entity(right).add_child(anyway);
    }
    let confirm = foot::spawn_confirm(commands, drawn, look, pile, true);
    commands.entity(right).add_child(confirm);
    commands.entity(bar).add_children(&[left, right]);
    bar
}
