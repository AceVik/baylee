//! The hand's sort buttons, at the shelf's left end.
//!
//! The owner moved them to the window's edge and had them smaller than an
//! answer on 19.09.2026, and took their words on 26.12.2026: an icon each and
//! the tooltip. They are the size of the doors at the other end since, so the
//! two ends match. What they set is a preference of the client's
//! (`hand_order`), which the engine never hears of.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use crate::hand_order::HandOrder;

/// How wide a window has to be before the hand is sorted by five buttons
/// rather than by one that goes through the orders. Under it the four others
/// would take their room from the question.
const WIDE_ENOUGH_FOR_FIVE: i32 = 1400;

/// The orders that stand there as buttons: all five, or in a narrow window
/// and under a finger the one the hand is in. A replay's bar takes the whole
/// shelf, and a spectator has no hand to sort.
pub(super) fn orders(duel: &Duel, window_w: i32, controls: Controls) -> Vec<HandOrder> {
    if duel.replay.is_some() || duel.watching || duel.my_seat_eliminated() {
        Vec::new()
    } else if window_w >= WIDE_ENOUGH_FOR_FIVE && !controls.gestures {
        HandOrder::ALL.to_vec()
    } else {
        vec![duel.hand_order]
    }
}

/// What so many buttons take of the shelf, the window's edge counted in.
#[allow(clippy::cast_precision_loss)] // five at most
pub(super) fn reserved(buttons: usize, controls: Controls) -> f32 {
    let gaps = buttons.saturating_sub(1) as f32;
    EDGE + buttons as f32 * controls.icon() + gaps * icons::ICON_GAP
}

/// The one that stands beside a phone's hand: the order it is in, and the
/// next one by a press.
pub(super) fn one(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    controls: Controls,
    current: HandOrder,
) -> Entity {
    let look = Look::door(false);
    let button = icons::icon_button(commands, fonts, controls, mark(current), look);
    let next = current.next();
    let says = Phrase::SortHandNext.fill(lang, &[next.label(lang)]);
    commands.entity(button).insert((
        MenuButton {
            action: MenuAction::SortHand(next),
        },
        icons::tip(lang, name(current).text(lang), None, &says),
    ));
    button
}

/// The row of them.
pub(super) fn spawn(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    controls: Controls,
    orders: &[HandOrder],
    current: HandOrder,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(EDGE),
                top: px(LEDGE_PAD_Y - LIP),
                column_gap: px(icons::ICON_GAP),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let alone = orders.len() == 1;
    for &order in orders {
        let look = Look::lit(order == current);
        let button = icons::icon_button(commands, fonts, controls, mark(order), look);
        let next = order.next();
        let says = if alone {
            Phrase::SortHandNext.fill(lang, &[next.label(lang)])
        } else if order == current {
            Phrase::SortHandNow.text(lang).to_owned()
        } else {
            Phrase::SortHandPress.text(lang).to_owned()
        };
        commands.entity(button).insert((
            MenuButton {
                action: MenuAction::SortHand(if alone { next } else { order }),
            },
            icons::tip(lang, name(order).text(lang), None, &says),
        ));
        commands.entity(row).add_child(button);
    }
    row
}

const fn mark(order: HandOrder) -> char {
    match order {
        HandOrder::Draw => baylee_client_core::tableicons::ZONES[0],
        HandOrder::Mana => '\u{f162}', // numeric ascending
        HandOrder::Name => '\u{f15d}', // alphabetic ascending
        // Shapes. The layer-group it was stands for the stack at the shelf's
        // other end, and neither has a word beside it any more.
        HandOrder::Type => '\u{f61f}',
        HandOrder::Color => '\u{f53f}', // palette
    }
}

const fn name(order: HandOrder) -> Phrase {
    match order {
        HandOrder::Draw => Phrase::SortHandDraw,
        HandOrder::Mana => Phrase::SortHandMana,
        HandOrder::Name => Phrase::SortHandName,
        HandOrder::Type => Phrase::SortHandType,
        HandOrder::Color => Phrase::SortHandColor,
    }
}
