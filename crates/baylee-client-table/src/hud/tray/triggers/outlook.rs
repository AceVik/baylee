//! What the order leads to, as far as it is certain: beside each row the
//! totals as they stand once it has resolved, and in the foot the end of it.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use baylee_client_core::triggerorder::forecast::{Ending, Forecast, Moved};
use baylee_core::ids::PlayerId;

/// A forecast with the names it is told in.
pub(super) struct Outlook {
    pub forecast: Forecast,
    /// Whether any row says anything, so the column is worth its room.
    pub speaks: bool,
}

/// One line of it: a player, or every opponent at once.
struct Told {
    who: String,
    moved: Moved,
    /// The totals afterwards are the same for all it speaks of.
    same: bool,
}

impl Outlook {
    pub fn of(drawn: &Drawn<'_>, runs: &[Vec<ObjectId>]) -> Self {
        let forecast = drawn.sheet.forecast(runs);
        let speaks = forecast
            .steps
            .iter()
            .any(|step| step.open || step.never || !step.moved.is_empty());
        Self { forecast, speaks }
    }
}

/// A player by the name the table gives them.
fn name_of(drawn: &Drawn<'_>, who: PlayerId) -> String {
    if who == drawn.grid.view.seat {
        return Phrase::You.text(drawn.lang).to_owned();
    }
    drawn
        .grid
        .statics
        .seats
        .iter()
        .find(|seat| seat.player == who)
        .map_or_else(String::new, |seat| seat.display_name.clone())
}

/// The lines for what moved: me first, and the opponents as one where the
/// same happens to all of them.
fn told(drawn: &Drawn<'_>, moved: &[Moved]) -> Vec<Told> {
    let me = drawn.grid.view.seat;
    let mut lines: Vec<Told> = moved
        .iter()
        .filter(|m| m.who == me)
        .map(|m| Told {
            who: name_of(drawn, m.who),
            moved: *m,
            same: true,
        })
        .collect();
    let others: Vec<&Moved> = moved.iter().filter(|m| m.who != me).collect();
    let playing = drawn
        .grid
        .view
        .seats
        .iter()
        .filter(|seat| seat.player != me && !seat.has_lost())
        .count();
    let alike = |a: &Moved, b: &Moved| {
        (a.life, a.poison, a.cards, a.falls) == (b.life, b.poison, b.cards, b.falls)
    };
    if others.len() > 1 && others.len() == playing && others.iter().all(|m| alike(m, others[0])) {
        lines.push(Told {
            who: Phrase::TriggerForecastEach.text(drawn.lang).to_owned(),
            moved: *others[0],
            same: others.iter().all(|m| {
                (m.life_after, m.poison_after) == (others[0].life_after, others[0].poison_after)
            }),
        });
    } else {
        lines.extend(others.into_iter().map(|m| Told {
            who: name_of(drawn, m.who),
            moved: *m,
            same: true,
        }));
    }
    lines
}

/// The whole of it in words, for the tooltip.
fn in_words(drawn: &Drawn<'_>, moved: &[Moved]) -> Vec<String> {
    let lang = drawn.lang;
    let mut said = Vec::new();
    for m in moved {
        let who = name_of(drawn, m.who);
        if m.life != 0 {
            said.push(Phrase::TriggerForecastLife.fill(
                lang,
                &[
                    &who,
                    &(m.life_after - m.life).to_string(),
                    &m.life_after.to_string(),
                ],
            ));
        }
        if m.poison != 0 {
            said.push(
                Phrase::TriggerForecastPoison.fill(lang, &[&who, &m.poison_after.to_string()]),
            );
        }
        if m.cards != 0 {
            said.push(Phrase::TriggerForecastCards.fill(lang, &[&who, &m.cards.to_string()]));
        }
        if m.falls {
            said.push(Phrase::TriggerForecastFalls.fill(lang, &[&who]));
        }
    }
    said
}

fn signed(n: i64) -> String {
    if n < 0 {
        format!("\u{2212}{}", n.unsigned_abs())
    } else {
        format!("+{n}")
    }
}

/// The figures of one line: life, poison, cards, and whether the player is
/// out. `from` also says where the life came from.
fn figures(
    commands: &mut Commands,
    pen: Pen<'_>,
    into: Entity,
    told: &Told,
    size: f32,
    from: bool,
) {
    let m = &told.moved;
    let mut put = |glyph: Option<char>, text: String, ink: Color, bold: bool| {
        if let Some(glyph) = glyph {
            let glyph = mark(commands, pen, glyph, size * 0.78, SOFT);
            commands.entity(into).add_child(glyph);
        }
        if !text.is_empty() {
            let text = say(commands, pen, &text, (size, ink), bold, false);
            commands.entity(into).add_child(text);
        }
    };
    if m.life != 0 {
        if from && told.same {
            put(
                Some('\u{f004}'),
                format!("{} \u{2192}", m.life_after - m.life),
                SOFT,
                false,
            );
            put(None, m.life_after.to_string(), palette::DOCK_INK, true);
        } else {
            put(Some('\u{f004}'), signed(m.life), SOFT, false);
            if told.same {
                put(None, m.life_after.to_string(), palette::DOCK_INK, true);
            }
        }
    }
    if m.poison != 0 {
        put(
            Some('\u{f780}'),
            m.poison_after.to_string(),
            palette::DOCK_INK,
            true,
        );
    }
    if m.cards != 0 {
        put(Some('\u{f24d}'), signed(m.cards), palette::DOCK_INK, true);
    }
    if m.falls {
        put(Some('\u{f54c}'), String::new(), palette::DANGER, true);
    }
}

/// Lines a row has room for.
const LINES: usize = 2;

/// What stands beside one row.
pub(super) fn spawn_step(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    outlook: &Outlook,
    place: usize,
) -> Entity {
    let cell = commands
        .spawn((
            Node {
                width: look.px(look.outlook()),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                justify_content: JustifyContent::Center,
                row_gap: look.px(if look.close { 1.0 } else { 4.0 }),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let Some(step) = outlook.forecast.steps.get(place) else {
        return cell;
    };
    let pen = drawn.pen(look);
    let size = if look.close { 12.0 } else { 13.5 };
    let mut hint = Vec::new();
    if step.never {
        hint.push(Phrase::TriggerForecastNever.text(drawn.lang).to_owned());
        let row = line(commands, look, 5.0, JustifyContent::FlexEnd);
        let glyph = mark(commands, pen, '\u{f05e}', size * 0.9, SOFT);
        commands.entity(row).add_child(glyph);
        commands.entity(cell).add_child(row);
    }
    let lines = told(drawn, &step.moved);
    for told in lines.iter().take(LINES) {
        let row = line(commands, look, 5.0, JustifyContent::FlexEnd);
        if !look.narrow {
            // The name stands beside its figure, and gives way to it.
            let who = say(commands, pen, &told.who, (size - 1.5, SOFT), false, false);
            let holder = commands
                .spawn((
                    Node {
                        min_width: look.px(0),
                        flex_shrink: 1.0,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .add_child(who)
                .id();
            commands.entity(row).add_child(holder);
        }
        figures(commands, pen, row, told, size, false);
        commands.entity(cell).add_child(row);
    }
    hint.extend(in_words(drawn, &step.moved));
    if step.open {
        hint.push(Phrase::TriggerForecastOpen.text(drawn.lang).to_owned());
        let row = line(commands, look, 5.0, JustifyContent::FlexEnd);
        let glyph = mark(commands, pen, '\u{f141}', size, SOFT);
        commands.entity(row).add_child(glyph);
        commands.entity(cell).add_child(row);
    }
    if !hint.is_empty() {
        commands.entity(cell).insert((
            Hint(hint.join("\n")),
            // The row under it still answers the pointer.
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ));
    }
    cell
}

/// The end of it, in the foot.
pub(super) fn spawn_total(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    outlook: &Outlook,
) -> Entity {
    let pen = drawn.pen(look);
    let total = line(commands, look, 16.0, JustifyContent::FlexEnd);
    let forecast = &outlook.forecast;
    let lang = drawn.lang;
    let mut hint = vec![Phrase::TriggerForecast.text(lang).to_owned()];
    let ending = match forecast.ending {
        Ending::GoesOn => None,
        Ending::Won => Some(('\u{f091}', Phrase::TriggerForecastWon, palette::CANDLE)),
        Ending::Lost => Some(('\u{f54c}', Phrase::TriggerForecastLost, palette::DANGER)),
        Ending::Drawn => Some(('\u{f24e}', Phrase::TriggerForecastDrawn, palette::DOCK_INK)),
    };
    let lines = told(drawn, &forecast.total);
    let room = if look.narrow || ending.is_some() {
        2
    } else {
        3
    };
    for told in lines.iter().take(room) {
        let one = line(commands, look, 5.0, JustifyContent::FlexEnd);
        let who = say(commands, pen, &told.who, (12.0, SOFT), false, false);
        commands.entity(one).add_child(who);
        figures(commands, pen, one, told, 13.5, true);
        commands.entity(total).add_child(one);
    }
    if lines.len() > room {
        let more = say(
            commands,
            pen,
            &format!("+{}", lines.len() - room),
            (12.0, SOFT),
            true,
            false,
        );
        commands.entity(total).add_child(more);
    }
    if let Some((glyph, phrase, ink)) = ending {
        let one = line(commands, look, 6.0, JustifyContent::FlexEnd);
        let glyph = mark(commands, pen, glyph, 13.0, ink);
        let words = say(commands, pen, phrase.text(lang), (13.5, ink), true, false);
        commands.entity(one).add_children(&[glyph, words]);
        commands.entity(total).add_child(one);
    }
    if forecast.open > 0 {
        let one = line(commands, look, 4.0, JustifyContent::FlexEnd);
        let glyph = mark(commands, pen, '\u{f141}', 12.0, SOFT);
        let count = say(
            commands,
            pen,
            &format!("\u{d7}{}", forecast.open),
            (12.0, SOFT),
            false,
            false,
        );
        commands.entity(one).add_children(&[glyph, count]);
        commands.entity(total).add_child(one);
    }
    hint.extend(in_words(drawn, &forecast.total));
    if outlook.speaks {
        commands
            .entity(total)
            .insert((Hint(hint.join("\n")), Pickable::default()));
    }
    total
}
