//! The counts of this device, on a card that lies over the rows: opening it
//! moves nothing.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use baylee_client_core::triggerorder::TriggerKey;
use baylee_client_core::triggerorder::sheet::key_of;

/// Orders listed.
const ORDERS: usize = 3;

/// The width of a column of figures.
const COLUMN: f32 = 44.0;

/// One line: a name, and a figure for this game and one for every game.
fn fact(
    commands: &mut Commands,
    look: Look,
    card: Entity,
    name: Entity,
    figures: [Option<Entity>; 2],
) {
    let row = line(commands, look, 0.0, JustifyContent::FlexStart);
    let holder = line(commands, look, 0.0, JustifyContent::FlexStart);
    commands
        .entity(holder)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = look.px(0);
        });
    commands.entity(holder).add_child(name);
    commands.entity(row).add_child(holder);
    for figure in figures {
        let cell = line(commands, look, 4.0, JustifyContent::FlexEnd);
        commands
            .entity(cell)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.width = look.px(COLUMN);
                node.flex_shrink = 0.0;
            });
        if let Some(figure) = figure {
            commands.entity(cell).add_child(figure);
        }
        commands.entity(row).add_child(cell);
    }
    commands.entity(card).add_child(row);
}

#[allow(clippy::too_many_lines)] // one card, read from the top
pub(super) fn spawn(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let counted = drawn.sheet.counted();
    let card = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: look.px(SIDE),
                top: look.px(0),
                width: look.px(320.0_f32.min(look.width - 2.0 * SIDE)),
                flex_direction: FlexDirection::Column,
                row_gap: look.px(7),
                padding: UiRect::all(look.px(14)),
                border: UiRect::all(look.px(1)),
                border_radius: BorderRadius::all(look.px(RADIUS)),
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND),
            BorderColor::all(palette::DOCK_EDGE),
            palette::elevation_sheet(),
            ZIndex(3),
        ))
        .id();
    let words = Phrase::TriggerStats.text(lang);
    let (title, says) = words.split_once('\n').unwrap_or((words, ""));
    let head = line(commands, look, GAP, JustifyContent::SpaceBetween);
    let title = say(commands, pen, title, (14.0, palette::DOCK_INK), true, false);
    let forget = key(
        commands,
        pen,
        look,
        '\u{f1f8}',
        TriggerPress::Forget,
        Phrase::SeatKeyForget.text(lang).to_owned(),
        &Tells::Ready,
    );
    commands.entity(head).add_children(&[title, forget]);
    commands.entity(card).add_child(head);

    let quiet =
        |commands: &mut Commands, words: &str| say(commands, pen, words, (12.0, SOFT), false, true);
    let figure = |commands: &mut Commands, n: u64| {
        let n = n.to_string();
        Some(say(
            commands,
            pen,
            &n,
            (12.5, palette::DOCK_INK),
            true,
            false,
        ))
    };
    // This game, and every game: under the marks the foot uses for them.
    let heads = [foot::told(Reach::Game).0, foot::told(Reach::Always).0]
        .map(|glyph| Some(mark(commands, pen, glyph, 11.0, SOFT)));
    let met = quiet(commands, Phrase::TriggerStatsMet.text(lang));
    if counted.in_all == 0 {
        let none = say(
            commands,
            pen,
            Phrase::TriggerStatsNone.text(lang),
            (12.5, palette::DOCK_INK),
            false,
            true,
        );
        fact(commands, look, card, none, heads);
        commands.entity(met).despawn();
    } else {
        let blank = quiet(commands, "");
        fact(commands, look, card, blank, heads);
        let figures = [counted.in_game, counted.in_all].map(|n| figure(commands, n.into()));
        fact(commands, look, card, met, figures);
        for (order, times) in counted.orders.iter().take(ORDERS) {
            let order = say(
                commands,
                pen,
                &named(drawn, order),
                (12.0, palette::DOCK_INK),
                false,
                true,
            );
            let times = figure(commands, u64::from(*times));
            fact(commands, look, card, order, [None, times]);
        }
    }
    let rules = quiet(commands, Phrase::TriggerStatsRules.text(lang));
    let figures = [counted.answered.0.into(), counted.answered.1].map(|n| figure(commands, n));
    fact(commands, look, card, rules, figures);
    if !counted.brought.is_nothing() {
        let row = line(commands, look, GAP, JustifyContent::SpaceBetween);
        let name = say(
            commands,
            pen,
            Phrase::TriggerStatsBrought.text(lang),
            (12.0, SOFT),
            false,
            true,
        );
        let sums = line(commands, look, 6.0, JustifyContent::FlexEnd);
        let brought = counted.brought;
        for (glyph, n) in [
            ('\u{f004}', brought.life),
            ('\u{f7a9}', brought.taken),
            ('\u{f24d}', brought.cards),
        ] {
            if n != 0 {
                let glyph = mark(commands, pen, glyph, 10.5, SOFT);
                let n = say(
                    commands,
                    pen,
                    &n.to_string(),
                    (12.5, palette::DOCK_INK),
                    true,
                    false,
                );
                commands.entity(sums).add_children(&[glyph, n]);
            }
        }
        commands.entity(row).add_children(&[name, sums]);
        commands.entity(card).add_child(row);
    }
    let says = say(commands, pen, says.trim(), (11.0, SOFT), false, true);
    commands.entity(card).add_child(says);
    commands
        .entity(card)
        .insert(Hint(Phrase::TriggerStatsSplit.fill(
            lang,
            &[&counted.in_game.to_string(), &counted.in_all.to_string()],
        )));
    card
}

/// An order by the cards it names, the first to resolve first.
fn named(drawn: &Drawn<'_>, order: &[TriggerKey]) -> String {
    let names: Vec<String> = order
        .iter()
        .filter_map(|key| {
            drawn
                .grid
                .view
                .trigger_order
                .iter()
                .find(|trigger| key_of(trigger).as_ref() == Some(key))
        })
        .map(|trigger| row::name_of(drawn, trigger))
        .collect();
    names.join(" \u{2192} ")
}
