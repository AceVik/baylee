//! The zone dialog's body while a `Pending::Arrange` is being answered.
//!
//! A few cards lie in **trays**: one for each place they can go, side by
//! side, with its name over it and a number on every card that says when its
//! turn comes. Where the piles are long or the dialog is narrow they stand one
//! over the other instead, a heading over each and its **end** under it.
//!
//! A card is carried to its place ([`super::drag`]), or pressed and then its
//! place: a held card goes before the card that is pressed, and to the end of
//! a pile by a press on its tray, or on the end where there is none. Without
//! that the last place of a pile, and any place at all in an empty one, could
//! be reached by carrying and with the keyboard alone.
//!
//! The model is `baylee_client_core::arrange::Arrangement` and every decision
//! is made there: which rows exist, what each is called, whether its end
//! would take the card. This file draws what it says.

use super::few::{TRAYS_GAP, TRAYS_PAD};
use super::rows::spawn_rows;
use super::tiles::spawn_tiles;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::hud::{ArrangeSlot, ArrangeTray};
use baylee_client_core::arrange::{Arrangement, Row};
use baylee_client_core::browser::Line;

/// How tall a pile's end stands: a finger's width, and the same whatever the
/// view, because it is a place to tap and not a card.
const END_H: f32 = 30.0;

/// How high the name over a tray is, and the line under it.
pub(super) fn tray_head() -> f32 {
    if FINGER.get().phone { 24.0 } else { 42.0 }
}

/// The lines of one shape or the other.
fn spawn_lines(
    commands: &mut Commands,
    list: Entity,
    lines: &[Line],
    mode: ViewMode,
    ctx: &GridCtx<'_>,
    stores: &mut Stores<'_, '_, '_>,
) {
    match mode {
        ViewMode::Grid => spawn_tiles(commands, list, lines, ctx, stores),
        _ => spawn_rows(commands, list, lines, mode == ViewMode::Large, ctx, stores),
    }
}

/// Every row of the arrangement with its cards. Rows the arrangement does not
/// hold (a card revealed beside the question) follow, as the dialog draws
/// them anywhere else.
pub(super) fn spawn_piles(
    commands: &mut Commands,
    list: Entity,
    arrangement: &Arrangement,
    lines: &[Line],
    (mode, tray): (ViewMode, Option<f32>),
    ctx: &GridCtx<'_>,
    stores: &mut Stores<'_, '_, '_>,
) {
    // Whose library a library pile goes into, when it is another player's
    // (Architects of Will aimed at them): named on its heading.
    let library = ctx
        .interaction
        .and_then(|i| i.library_in(ctx.view))
        .map(|owner| seat_name(ctx.lang, Some(ctx.statics), owner));
    let beside = tray.map(|_| spawn_tray_row(commands, list));
    // `Browser::rows` lists an arrangement row by row, so each pile is one
    // unbroken run of the list and the loose rows are its tail.
    let mut from = 0;
    for row in arrangement.rows() {
        let run = lines[from..]
            .iter()
            .take_while(|line| line.row.pile == Some(row))
            .count();
        let run = &lines[from..from + run];
        from += run.len();
        let label = arrangement.label_text(row, ctx.lang, library.as_deref());
        if let (Some(beside), Some(wide)) = (beside, tray) {
            let plate = spawn_plate(commands, ctx, arrangement, row, &label);
            let inner = GridCtx {
                measure: wide - 2.0 * (TRAYS_PAD + 1.0),
                side: 0.0,
                ..*ctx
            };
            if run.is_empty() {
                let empty = spawn_empty_place(commands, ctx, arrangement.can_place(row));
                commands.entity(plate).add_child(empty);
            } else {
                spawn_lines(commands, plate, run, mode, &inner, stores);
            }
            commands.entity(beside).add_child(plate);
            continue;
        }
        let head = spawn_pile_head(commands, ctx.lang, ctx.fonts, arrangement, row, &label);
        commands.entity(list).add_child(head);
        spawn_lines(commands, list, run, mode, ctx, stores);
        if let Some(end) = spawn_pile_end(commands, ctx.lang, ctx.fonts, arrangement, row) {
            commands.entity(list).add_child(end);
        }
    }
    spawn_lines(commands, list, &lines[from..], mode, ctx, stores);
}

/// What the trays stand in.
fn spawn_tray_row(commands: &mut Commands, list: Entity) -> Entity {
    let row = commands
        .spawn((
            Node {
                column_gap: px(TRAYS_GAP),
                align_items: AlignItems::Stretch,
                padding: UiRect::axes(px(air(TRAY_SIDE)), px(air(TRAY_SIDE))),
                flex_grow: 1.0,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(list).add_child(row);
    row
}

/// The short name of a pile: where in the library its cards go, or the pile's
/// own word.
fn short(arrangement: &Arrangement, row: Row, lang: Lang) -> &'static str {
    match arrangement.label(row) {
        Phrase::ArrangeLibraryTop => Phrase::ArrangeTop,
        Phrase::ArrangeLibraryBottom => Phrase::ArrangeBottom,
        other => other,
    }
    .text(lang)
}

/// A tray that takes the held card: a breath of the candle, because it is a
/// large plate and its rim says it already.
const TRAY_OPEN: Color = Color::srgba(0.878, 0.604, 0.227, 0.04);

/// One tray: a plate with the pile's name on it. All of it takes the held
/// card while the pile has room for it.
fn spawn_plate(
    commands: &mut Commands,
    ctx: &GridCtx<'_>,
    arrangement: &Arrangement,
    row: Row,
    label: &str,
) -> Entity {
    let phone = FINGER.get().phone;
    let live = arrangement.can_place(row);
    let (ground, rim) = if live {
        (TRAY_OPEN, palette::CANDLE)
    } else {
        (palette::DIALOG_LIT.with_alpha(0.55), palette::DIALOG_LINE)
    };
    let plate = commands
        .spawn((
            ArrangeTray(row),
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                padding: UiRect::all(px(TRAYS_PAD)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(TRAY_RADIUS)),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(rim),
        ))
        .id();
    if live {
        commands.entity(plate).insert((
            ArrangeSlot(row),
            UiButton,
            Feel::tinting_to(TRAY_OPEN, palette::CANDLE_WASH),
        ));
    } else {
        commands.entity(plate).insert(Pickable::IGNORE);
    }
    let head = commands
        .spawn((
            Node {
                height: px(tray_head()),
                flex_direction: if phone {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                column_gap: px(8),
                row_gap: px(1),
                flex_shrink: 0.0,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let count = arrangement.cards(row).len().to_string();
    let name = Phrase::BrowseTabCount.fill(ctx.lang, &[short(arrangement, row, ctx.lang), &count]);
    let name = dialog_label(
        commands,
        ctx.fonts,
        &name,
        if phone { letters(12.0) } else { 15.0 },
        palette::DIALOG_INK,
    );
    let (says, ink) = if live {
        (Phrase::ArrangePutHere.text(ctx.lang), palette::CANDLE)
    } else {
        (label, palette::DIALOG_SOFT)
    };
    let says = elided(commands, tf(ctx.fonts, letters(11.5)), says, ink);
    commands.entity(head).add_children(&[name, says]);
    commands.entity(plate).add_child(head);
    plate
}

/// A tray nothing lies in: the outline of a card, and a word in it.
fn spawn_empty_place(commands: &mut Commands, ctx: &GridCtx<'_>, live: bool) -> Entity {
    let wide = ctx.large.map_or(TRAY_TILE_MAX, |large| large.card);
    let (rim, ink) = if live {
        (palette::CANDLE, palette::CANDLE)
    } else {
        (palette::DIALOG_LINE, palette::DIALOG_SOFT)
    };
    let words = if live {
        Phrase::ArrangePutHere
    } else {
        Phrase::ArrangeEmptyPile
    };
    let words = dialog_text(
        commands,
        ctx.fonts,
        words.text(ctx.lang),
        letters(11.5),
        ink,
    );
    let rows = ctx.large.is_none();
    commands
        .spawn((
            Node {
                width: if rows { percent(100) } else { px(wide) },
                height: px(if rows {
                    list_row().0
                } else {
                    wide * 88.0 / 63.0
                }),
                margin: UiRect::axes(if rows { px(0) } else { Val::Auto }, px(6)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: card_radius(wide),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(rim.with_alpha(0.7)),
            Pickable::IGNORE,
        ))
        .add_child(words)
        .id()
}

/// Where a pile's cards are going (`label`, `Arrangement::label_text`), how
/// many are in it, and a rule to the edge — the grid's run heading,
/// carrying a count because a pile's size is part of the answer.
fn spawn_pile_head(
    commands: &mut Commands,
    lang: Lang,
    fonts: &UiFonts,
    arrangement: &Arrangement,
    row: Row,
    label: &str,
) -> Entity {
    let head = commands
        .spawn((
            super::drag::PileHead(row),
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(TRAY_GAP),
                padding: UiRect::new(px(TRAY_SIDE), px(TRAY_SIDE), px(TRAY_TILE_GAP), px(0)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let count = arrangement.cards(row).len().to_string();
    let words = Phrase::BrowseTabCount.fill(lang, &[label, &count]);
    let words = dialog_label(commands, fonts, &words, 10.5, palette::DIALOG_SOFT);
    let rule = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                height: px(1),
                ..default()
            },
            BackgroundColor(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_children(&[words, rule]);
    head
}

/// The end of a pile: a button while a card is held that could go there, a
/// quiet "empty" while nothing is held and nothing is in it, and nothing at
/// all otherwise — a pile with cards in it already shows where it ends.
fn spawn_pile_end(
    commands: &mut Commands,
    lang: Lang,
    fonts: &UiFonts,
    arrangement: &Arrangement,
    row: Row,
) -> Option<Entity> {
    let live = arrangement.can_place(row);
    if !live && !arrangement.cards(row).is_empty() {
        return None;
    }
    let node = Node {
        height: px(END_H),
        margin: UiRect::axes(px(TRAY_SIDE), px(TRAY_ROW_PAD)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        flex_shrink: 0.0,
        border: UiRect::all(px(1)),
        border_radius: btn_radius(),
        ..default()
    };
    let end = if live {
        // Lit the way the sheet's other controls are: a wash that rises
        // under the pointer, and the candle for the line round it, which is
        // the colour this dialog gives whatever the held card can go to.
        commands
            .spawn((
                ArrangeSlot(row),
                UiButton,
                node,
                BackgroundColor(palette::CANDLE_WASH),
                BorderColor::all(palette::CANDLE),
                Feel::tinting_to(palette::CANDLE_WASH, palette::CANDLE_WASH_LIT),
            ))
            .id()
    } else {
        commands
            .spawn((
                node,
                BorderColor::all(palette::DIALOG_LINE),
                Pickable::IGNORE,
            ))
            .id()
    };
    let (words, ink) = if live {
        (Phrase::ArrangePutHere, palette::CANDLE)
    } else {
        (Phrase::ArrangeEmptyPile, palette::DIALOG_SOFT)
    };
    let words = dialog_text(commands, fonts, words.text(lang), 10.5, ink);
    commands.entity(end).add_child(words);
    Some(end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::ObjectId;
    use baylee_engine::choice::{ArrangePile, ArrangePlace};

    fn obj(n: u32) -> ObjectId {
        ObjectId::new(n, 0)
    }

    /// A scry of two, every card still on top.
    fn scry() -> Arrangement {
        Arrangement::new(
            &[obj(1), obj(2)],
            &[
                ArrangePile::up_to(ArrangePlace::LibraryTop, 2),
                ArrangePile::up_to(ArrangePlace::LibraryBottom, 2),
            ],
        )
    }

    /// Builds one pile's end and reports `(drawn, a tap on it places)`.
    fn end_of(arrangement: &Arrangement, row: Row) -> (bool, bool) {
        let mut app = App::new();
        let fonts = UiFonts {
            text: Handle::default(),
            medium: Handle::default(),
            bold: Handle::default(),
            italic: Handle::default(),
            medium_italic: Handle::default(),
            serif: Handle::default(),
            serif_italic: Handle::default(),
            icons: Handle::default(),
            mana: Handle::default(),
            signs: Handle::default(),
        };
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let end = {
            let mut commands = Commands::new(&mut queue, app.world());
            spawn_pile_end(&mut commands, Lang::En, &fonts, arrangement, row)
        };
        queue.apply(app.world_mut());
        let places = end.is_some_and(|e| {
            app.world()
                .entity(e)
                .get::<ArrangeSlot>()
                .is_some_and(|slot| slot.0 == row)
        });
        (end.is_some(), places)
    }

    /// The end is a control exactly while the model would take the held
    /// card there, a quiet "empty" on a pile with nothing in it, and not
    /// drawn at all under a pile whose cards already show where it ends.
    #[test]
    fn a_piles_end_is_a_control_only_while_it_would_take_the_held_card() {
        let mut a = scry();
        assert_eq!(end_of(&a, Row::Pile(0)), (false, false), "full and idle");
        assert_eq!(
            end_of(&a, Row::Pile(1)),
            (true, false),
            "an empty pile is still shown, and is no control while nothing is held"
        );
        a.toggle(obj(1));
        assert_eq!(end_of(&a, Row::Pile(0)), (true, true), "its own pile's end");
        assert_eq!(end_of(&a, Row::Pile(1)), (true, true), "the empty pile");
    }
}
