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

/// One figure beside a row: whose, what changes, and what it comes to.
struct Figure {
    who: String,
    glyph: Option<char>,
    change: String,
    result: String,
}

/// The width of a change with its mark, and of what it comes to.
const CHANGE: f32 = 40.0;
const RESULT: f32 = 26.0;
/// Room between two of a figure's parts.
const PART: f32 = 5.0;
/// The column's narrowest, and its widest.
const NARROWEST: f32 = 76.0;
const COLUMN: f32 = 186.0;
/// What a name is written smaller by than its figure.
const SMALLER: f32 = 1.5;

/// How wide this letter is written at most, near enough to lay a column out
/// by: a little over half as wide as it is high, and an East Asian one, whose
/// face is drawn larger, wider than that.
const fn letter(c: char, size: f32) -> f32 {
    if c >= '\u{1100}' {
        size * 1.2
    } else {
        size * 0.57
    }
}

/// A short name of broad letters is wider than their mean.
const SLACK: f32 = 4.0;

fn wide(text: &str, size: f32) -> f32 {
    SLACK + text.chars().map(|c| letter(c, size)).sum::<f32>()
}

/// As much of a name as there is room for, and that it goes on.
fn cut(name: &str, size: f32, room: f32) -> String {
    if wide(name, size) <= room {
        return name.to_owned();
    }
    let mut left = room - SLACK - letter('\u{2026}', size);
    let mut short: String = name
        .chars()
        .take_while(|c| {
            left -= letter(*c, size);
            left >= 0.0
        })
        .collect();
    short.truncate(short.trim_end().len());
    short.push('\u{2026}');
    short
}

/// The size of a figure beside a row.
const fn size(look: Look) -> f32 {
    if look.close { 12.0 } else { 13.5 }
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

    /// The width of the column: its widest entry's, or nothing where there is
    /// nothing to say.
    pub fn width(&self, drawn: &Drawn<'_>, look: Look) -> f32 {
        if !self.speaks {
            return 0.0;
        }
        let name = self
            .forecast
            .steps
            .iter()
            .filter(|_| !look.narrow)
            .flat_map(|step| told(drawn, &step.moved))
            .map(|told| wide(&told.who, size(look) - SMALLER) + PART)
            .fold(0.0, f32::max);
        (name + CHANGE + PART + RESULT).clamp(NARROWEST, COLUMN)
    }

    /// Whether the asking player is out once this row has resolved.
    pub fn ends_me(&self, drawn: &Drawn<'_>, place: usize) -> bool {
        self.forecast.steps.get(place).is_some_and(|step| {
            step.moved
                .iter()
                .any(|m| m.falls && m.who == drawn.grid.view.seat)
        })
    }

    /// Whether the game is over before this row resolves.
    pub fn never(&self, place: usize) -> bool {
        self.forecast
            .steps
            .get(place)
            .is_some_and(|step| step.never)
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

/// A change with its sign.
pub(super) fn signed(n: i64) -> String {
    if n < 0 {
        format!("\u{2212}{}", n.unsigned_abs())
    } else {
        format!("+{n}")
    }
}

/// What one player's totals do at one row, a figure for each.
fn figures(told: &Told) -> Vec<Figure> {
    let m = &told.moved;
    let after = |total: i64| {
        if told.same {
            total.to_string()
        } else {
            String::new()
        }
    };
    let mut figures = Vec::new();
    let mut put = |glyph: Option<char>, change: String, result: String| {
        figures.push(Figure {
            who: told.who.clone(),
            glyph,
            change,
            result,
        });
    };
    if m.life != 0 {
        put(Some('\u{f004}'), signed(m.life), after(m.life_after));
    }
    if m.poison != 0 {
        put(Some('\u{f780}'), signed(m.poison), after(m.poison_after));
    }
    if m.cards != 0 {
        put(Some('\u{f24d}'), signed(m.cards), String::new());
    }
    if m.falls && figures.is_empty() {
        put_out(&mut figures, told);
    }
    figures
}

/// A player who is out without any total having moved.
fn put_out(figures: &mut Vec<Figure>, told: &Told) {
    figures.push(Figure {
        who: told.who.clone(),
        glyph: None,
        change: String::new(),
        result: String::new(),
    });
}

/// The ink of a skull: red where it is the asking player's.
fn fallen(drawn: &Drawn<'_>, moved: &Moved) -> Color {
    if moved.who == drawn.grid.view.seat {
        RED
    } else {
        palette::DOCK_INK
    }
}

/// A part of a figure, of a width of its own, so that hearts stand under
/// hearts and numbers under numbers.
fn cell(commands: &mut Commands, look: Look, width: f32, justify: JustifyContent) -> Entity {
    let cell = line(commands, look, 4.0, justify);
    commands
        .entity(cell)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.width = look.px(width);
            node.flex_shrink = 0.0;
        });
    cell
}

/// Lines a row has room for.
const fn lines(look: Look) -> usize {
    if look.close { 2 } else { 3 }
}

/// What stands beside one row.
pub(super) fn spawn_step(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    outlook: &Outlook,
    place: usize,
) -> Entity {
    let column = commands
        .spawn((
            Node {
                width: look.px(look.outlook),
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
        return column;
    };
    let pen = drawn.pen(look);
    let size = size(look);
    let mut hint = Vec::new();
    if step.never {
        hint.push(Phrase::TriggerForecastNever.text(drawn.lang).to_owned());
        let row = line(commands, look, PART, JustifyContent::FlexEnd);
        let glyph = mark(commands, pen, '\u{f05e}', size, SOFT);
        commands.entity(row).add_child(glyph);
        commands.entity(column).add_child(row);
    }
    let figures: Vec<(Figure, Option<Color>)> = told(drawn, &step.moved)
        .iter()
        .flat_map(|told| {
            let mut figures = self::figures(told);
            let last = figures.len();
            figures
                .drain(..)
                .enumerate()
                .map(|(at, figure)| {
                    let out = told.moved.falls && at + 1 == last;
                    (figure, out.then(|| fallen(drawn, &told.moved)))
                })
                .collect::<Vec<_>>()
        })
        .collect();
    for (figure, out) in figures.iter().take(lines(look)) {
        let row = spawn_figure(commands, drawn, look, figure, *out);
        commands.entity(column).add_child(row);
    }
    hint.extend(in_words(drawn, &step.moved));
    if step.open {
        hint.push(Phrase::TriggerForecastOpen.text(drawn.lang).to_owned());
        let row = line(commands, look, PART, JustifyContent::FlexEnd);
        // It begins where a change would, so it stands in the grid.
        let cell = cell(
            commands,
            look,
            CHANGE + PART + RESULT,
            JustifyContent::FlexStart,
        );
        let open = say(
            commands,
            pen,
            Phrase::TriggerForecastOpenCell.text(drawn.lang),
            (size - SMALLER, SOFT.with_alpha(0.8)),
            false,
            false,
        );
        commands.entity(cell).add_child(open);
        commands.entity(row).add_child(cell);
        commands.entity(column).add_child(row);
    }
    if !hint.is_empty() {
        commands.entity(column).insert((
            Hint(hint.join("\n")),
            // The row under it still answers the pointer.
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ));
    }
    column
}

/// One figure: the name, the change under its mark, and what it comes to.
fn spawn_figure(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    figure: &Figure,
    out: Option<Color>,
) -> Entity {
    let pen = drawn.pen(look);
    let size = size(look);
    let row = line(commands, look, PART, JustifyContent::FlexEnd);
    if !look.narrow {
        // The name gives way to its figure.
        let room = COLUMN - CHANGE - RESULT - 2.0 * PART;
        let who = say(
            commands,
            pen,
            &cut(&figure.who, size - SMALLER, room),
            (size - SMALLER, SOFT),
            false,
            false,
        );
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
    let change = cell(commands, look, CHANGE, JustifyContent::FlexStart);
    if let Some(glyph) = figure.glyph {
        let glyph = mark(commands, pen, glyph, size * 0.78, SOFT);
        commands.entity(change).add_child(glyph);
    }
    let words = say(commands, pen, &figure.change, (size, SOFT), false, false);
    commands.entity(change).add_child(words);
    let result = cell(commands, look, RESULT, JustifyContent::FlexEnd);
    let says = match out {
        // Nobody needs the total of a player who is out.
        Some(ink) => mark(commands, pen, '\u{f54c}', size, ink),
        None => say(
            commands,
            pen,
            &figure.result,
            (size, palette::DOCK_INK),
            true,
            false,
        ),
    };
    commands.entity(result).add_child(says);
    commands.entity(row).add_children(&[change, result]);
    row
}

/// One player's end of it, from what to what.
fn spawn_sum(
    commands: &mut Commands,
    drawn: &Drawn<'_>,
    look: Look,
    told: &Told,
    ends: bool,
) -> Entity {
    let pen = drawn.pen(look);
    let m = &told.moved;
    let one = line(commands, look, PART, JustifyContent::FlexEnd);
    let who = say(commands, pen, &told.who, (12.0, SOFT), false, false);
    commands.entity(one).add_child(who);
    let mut put = |glyph: char, before: Option<i64>, after: String| {
        let glyph = mark(commands, pen, glyph, 10.5, SOFT);
        commands.entity(one).add_child(glyph);
        if let Some(before) = before {
            let before = format!("{before} \u{2192}");
            let before = say(commands, pen, &before, (13.5, SOFT), false, false);
            commands.entity(one).add_child(before);
        }
        let after = say(
            commands,
            pen,
            &after,
            (13.5, palette::DOCK_INK),
            true,
            false,
        );
        commands.entity(one).add_child(after);
    };
    for (glyph, by, after) in [
        ('\u{f004}', m.life, m.life_after),
        ('\u{f780}', m.poison, m.poison_after),
    ] {
        match (by, told.same) {
            (0, _) => {}
            (_, true) => put(glyph, Some(after - by), after.to_string()),
            (_, false) => put(glyph, None, signed(by)),
        }
    }
    if m.cards != 0 {
        put('\u{f24d}', None, signed(m.cards));
    }
    // Where the game ends, how it ends says who is out.
    if m.falls && !ends {
        let skull = mark(commands, pen, '\u{f54c}', 12.0, fallen(drawn, m));
        commands.entity(one).add_child(skull);
    }
    one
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
        Ending::Lost => Some(('\u{f54c}', Phrase::TriggerForecastLost, RED)),
        Ending::Drawn => Some(('\u{f24e}', Phrase::TriggerForecastDrawn, palette::DOCK_INK)),
    };
    let lines = told(drawn, &forecast.total);
    let room = if look.narrow || ending.is_some() {
        2
    } else {
        3
    };
    for told in lines.iter().take(room) {
        let one = spawn_sum(commands, drawn, look, told, ending.is_some());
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
        let count = say(
            commands,
            pen,
            &Phrase::TriggerForecastOpenCount.fill(lang, &[&forecast.open.to_string()]),
            (12.5, SOFT),
            false,
            false,
        );
        commands.entity(total).add_child(count);
    }
    hint.extend(in_words(drawn, &forecast.total));
    if outlook.speaks {
        commands
            .entity(total)
            .insert((Hint(hint.join("\n")), Pickable::default()));
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name is written whole where it fits, and else says that it goes on;
    /// what is left of it always fits.
    #[test]
    fn a_name_is_cut_to_its_room_and_says_so() {
        assert_eq!(cut("Jeder Gegner", 12.0, 100.0), "Jeder Gegner");
        for name in [
            "A very long name of a seat",
            "\u{5bfe}\u{6226}\u{76f8}\u{624b}\u{5168}\u{54e1}\u{306e}\u{540d}\u{524d}",
        ] {
            let short = cut(name, 12.0, 80.0);
            assert!(short.ends_with('\u{2026}') && wide(&short, 12.0) <= 80.0);
            assert!(!short.contains(" \u{2026}"), "{short}");
        }
        assert_eq!(cut("ab", 12.0, 0.0), "\u{2026}");
    }
}
