//! The two pages that stand in the rows' place between the head and the foot:
//! the counts of this device, and the keys. Opening one moves nothing, and
//! what sends the order stays where it is.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use crate::hud::ledge::menu::remembered::order_strip;
use baylee_client_core::triggerorder::TriggerKey;

/// Orders listed.
const ORDERS: usize = 3;
/// The width of a column of figures.
const COLUMN: f32 = 58.0;
/// The width of a card's picture in an order.
const PICTURE: f32 = 20.0;
/// The width of a key's cap.
const CAP: f32 = 108.0;

/// The ground a page is written on: as large as the rows, and over them.
fn page(commands: &mut Commands, look: Look) -> Entity {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                column_gap: look.px(2.0 * SIDE),
                padding: UiRect::axes(look.px(SIDE), look.px(if look.short { 6.0 } else { 12.0 })),
                align_items: AlignItems::FlexStart,
                overflow: Overflow::scroll_y(),
                ..default()
            },
            crate::hud::Scrolls,
            ScrollPosition::default(),
            BackgroundColor(palette::DOCK_GROUND.with_alpha(1.0)),
            ZIndex(3),
            Pickable::default(),
        ))
        .id()
}

/// One of the page's two halves.
fn half(commands: &mut Commands, look: Look) -> Entity {
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: look.px(0),
                min_width: look.px(0),
                row_gap: look.px(if look.close { 5.0 } else { 9.0 }),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// One line of the counts: a name, and what stands in the columns.
fn fact(commands: &mut Commands, look: Look, into: Entity, name: Entity, figures: &[Entity]) {
    let row = line(commands, look, 0.0, JustifyContent::SpaceBetween);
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
        commands.entity(cell).add_child(*figure);
        commands.entity(row).add_child(cell);
    }
    commands.entity(into).add_child(row);
}

/// The counts of this device.
#[allow(clippy::too_many_lines)] // one page, read from the top
pub(super) fn spawn_counts(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Entity {
    let pen = drawn.pen(look);
    let lang = drawn.lang;
    let counted = drawn.sheet.counted();
    let page = page(commands, look);
    let quiet = |commands: &mut Commands, words: &str| {
        say(commands, pen, words, (12.5, SOFT), false, false)
    };
    let figure = |commands: &mut Commands, words: &str| {
        say(commands, pen, words, (13.0, palette::DOCK_INK), true, false)
    };

    let left = half(commands, look);
    let blank = quiet(commands, "");
    let heads = [Phrase::TriggerStatsGame, Phrase::TriggerStatsAll]
        .map(|head| say(commands, pen, head.text(lang), (11.5, SOFT), false, false));
    fact(commands, look, left, blank, &heads);
    let met = quiet(commands, Phrase::TriggerStatsMet.text(lang));
    let times = [counted.in_game, counted.in_all].map(|n| figure(commands, &n.to_string()));
    fact(commands, look, left, met, &times);
    let rules = quiet(commands, Phrase::TriggerStatsRules.text(lang));
    let times = [u64::from(counted.answered.0), counted.answered.1]
        .map(|n| figure(commands, &n.to_string()));
    fact(commands, look, left, rules, &times);
    if !counted.brought.is_nothing() {
        let row = line(commands, look, 14.0, JustifyContent::SpaceBetween);
        let name = quiet(commands, Phrase::TriggerStatsBrought.text(lang));
        let sums = line(commands, look, 14.0, JustifyContent::FlexEnd);
        let brought = counted.brought;
        for (who, glyph, n) in [
            (Phrase::You, '\u{f004}', brought.life),
            (Phrase::RankedOpponents, '\u{f004}', -brought.taken),
            (Phrase::You, '\u{f24d}', brought.cards),
        ] {
            if n == 0 {
                continue;
            }
            let one = line(commands, look, 4.0, JustifyContent::FlexEnd);
            let who = say(commands, pen, who.text(lang), (12.0, SOFT), false, false);
            let glyph = mark(commands, pen, glyph, 10.5, SOFT);
            let n = figure(commands, &outlook::signed(n));
            commands.entity(one).add_children(&[who, glyph, n]);
            commands.entity(sums).add_child(one);
        }
        commands.entity(row).add_children(&[name, sums]);
        commands.entity(left).add_child(row);
    }

    let right = half(commands, look);
    let head = line(commands, look, GAP, JustifyContent::SpaceBetween);
    let title = if counted.orders.is_empty() {
        Phrase::TriggerStatsNone
    } else {
        Phrase::TriggerStatsOrders
    };
    let title = say(commands, pen, title.text(lang), (12.5, SOFT), false, true);
    let forget = key(
        commands,
        pen,
        look,
        '\u{f1f8}',
        TriggerPress::Forget,
        {
            let words = Phrase::TriggerStats.text(lang);
            let says = words.split_once('\n').map_or("", |(_, says)| says);
            format!("{}\n{says}", Phrase::SeatKeyForget.text(lang))
        },
        &Tells::Ready,
    );
    commands
        .entity(forget)
        .entry::<Node>()
        .and_modify(move |mut node| {
            if !look.touch {
                node.width = look.px(24);
                node.height = look.px(24);
            }
            node.margin = UiRect::vertical(look.px(-4));
        });
    commands.entity(head).add_children(&[title, forget]);
    commands.entity(right).add_child(head);
    for (order, times) in counted.orders.iter().take(ORDERS) {
        let strip = order_strip(commands, pen.fonts, order, PICTURE * look.zoom, SOFT);
        commands
            .entity(strip)
            .insert((Hint(named(drawn, order)), Pickable::default()));
        let times = figure(commands, &format!("\u{d7}{times}"));
        fact(commands, look, right, strip, &[times]);
    }
    commands.entity(page).add_children(&[left, right]);
    page
}

/// An order by the cards it names, the first to resolve first.
fn named(drawn: &Drawn<'_>, order: &[TriggerKey]) -> String {
    let names: Vec<String> = order
        .iter()
        .map(|key| {
            crate::hud::ledge::menu::remembered::describe(*key, drawn.lang, Some(drawn.faces.texts))
                .0
        })
        .collect();
    names.join(" \u{2192} ")
}

/// The keys, each on its cap beside what it does.
pub(super) fn spawn_keys(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Entity {
    let pen = drawn.pen(look);
    let page = page(commands, look);
    let halves = [half(commands, look), half(commands, look)];
    let lines: Vec<(&str, &str)> = Phrase::TriggerSortKeys
        .text(drawn.lang)
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once('|'))
        .collect();
    let middle = lines.len().div_ceil(2);
    for (at, (caps, does)) in lines.into_iter().enumerate() {
        let row = line(commands, look, GAP, JustifyContent::FlexStart);
        let cap = say(
            commands,
            pen,
            caps.trim(),
            (12.0, palette::DOCK_INK),
            true,
            false,
        );
        let cap = commands
            .spawn((
                Node {
                    width: look.px(CAP),
                    padding: UiRect::axes(look.px(6), look.px(2)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(look.px(1)),
                    border_radius: BorderRadius::all(look.px(4)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(KEY),
                BorderColor::all(EDGE),
                Pickable::IGNORE,
            ))
            .add_child(cap)
            .id();
        let does = say(commands, pen, does.trim(), (12.5, SOFT), false, true);
        commands.entity(row).add_children(&[cap, does]);
        commands.entity(halves[at / middle]).add_child(row);
    }
    commands.entity(page).add_children(&halves);
    page
}
