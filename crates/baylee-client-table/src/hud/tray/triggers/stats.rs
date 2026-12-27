//! The counts of this device, on a card that lies over the rows: opening it
//! moves nothing.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use baylee_client_core::triggerorder::TriggerKey;
use baylee_client_core::triggerorder::sheet::key_of;

/// Orders listed.
const ORDERS: usize = 3;

fn fact(commands: &mut Commands, fonts: &UiFonts, card: Entity, name: &str, value: &str) {
    let row = line(commands, GAP, JustifyContent::SpaceBetween);
    let name = say(commands, fonts, name, (12.0, SOFT), false, true);
    let value = say(
        commands,
        fonts,
        value,
        (12.5, palette::DOCK_INK),
        true,
        false,
    );
    commands.entity(row).add_children(&[name, value]);
    commands.entity(card).add_child(row);
}

#[allow(clippy::too_many_lines)] // one card, read from the top
pub(super) fn spawn(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Entity {
    let fonts = drawn.grid.fonts;
    let lang = drawn.lang;
    let counted = drawn.sheet.counted();
    let card = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(SIDE),
                top: px(if look.short { 52.0 } else { look.key() + 16.0 }),
                width: px(340.0_f32.min(look.width - 2.0 * SIDE)),
                flex_direction: FlexDirection::Column,
                row_gap: px(7),
                padding: UiRect::all(px(14)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(RADIUS)),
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
    let head = line(commands, GAP, JustifyContent::SpaceBetween);
    let title = say(
        commands,
        fonts,
        title,
        (14.0, palette::DOCK_INK),
        true,
        false,
    );
    let forget = key(
        commands,
        fonts,
        look,
        '\u{f1f8}',
        TriggerPress::Forget,
        Phrase::SeatKeyForget.text(lang).to_owned(),
        &Tells::Ready,
    );
    commands.entity(head).add_children(&[title, forget]);
    commands.entity(card).add_child(head);

    let split = |game: &dyn ToString, all: &dyn ToString| {
        Phrase::TriggerStatsSplit.fill(lang, &[&game.to_string(), &all.to_string()])
    };
    if counted.in_all == 0 {
        let none = say(
            commands,
            fonts,
            Phrase::TriggerStatsNone.text(lang),
            (12.5, palette::DOCK_INK),
            false,
            true,
        );
        commands.entity(card).add_child(none);
    } else {
        fact(
            commands,
            fonts,
            card,
            Phrase::TriggerStatsMet.text(lang),
            &split(&counted.in_game, &counted.in_all),
        );
        for (order, times) in counted.orders.iter().take(ORDERS) {
            let row = line(commands, GAP, JustifyContent::SpaceBetween);
            let order = say(
                commands,
                fonts,
                &named(drawn, order),
                (12.0, palette::DOCK_INK),
                false,
                true,
            );
            let holder = commands
                .spawn((
                    Node {
                        flex_shrink: 1.0,
                        min_width: px(0),
                        padding: UiRect::left(px(10)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .add_child(order)
                .id();
            let times = say(
                commands,
                fonts,
                &format!("\u{d7}{times}"),
                (12.5, palette::CANDLE),
                true,
                false,
            );
            commands.entity(row).add_children(&[holder, times]);
            commands.entity(card).add_child(row);
        }
    }
    fact(
        commands,
        fonts,
        card,
        Phrase::TriggerStatsRules.text(lang),
        &split(&counted.answered.0, &counted.answered.1),
    );
    if !counted.brought.is_nothing() {
        let row = line(commands, GAP, JustifyContent::SpaceBetween);
        let name = say(
            commands,
            fonts,
            Phrase::TriggerStatsBrought.text(lang),
            (12.0, SOFT),
            false,
            true,
        );
        let sums = line(commands, 6.0, JustifyContent::FlexEnd);
        let brought = counted.brought;
        for (glyph, n) in [
            ('\u{f004}', brought.life),
            ('\u{f7a9}', brought.taken),
            ('\u{f24d}', brought.cards),
        ] {
            if n != 0 {
                let glyph = mark(commands, fonts, glyph, 10.5, SOFT);
                let n = say(
                    commands,
                    fonts,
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
    let says = say(commands, fonts, says.trim(), (11.0, SOFT), false, true);
    commands.entity(card).add_child(says);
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
