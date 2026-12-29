//! The letters a controller writes with where a question is a name: a card's
//! or a creature type's. They are drawn while a controller is in hand and such
//! a question stands, and each is a control like any other on the table. The
//! rows of the question narrow with every letter, so three or four will do.
//!
//! What is written is what the chooser searches for in the English name and in
//! the one of the player's language, beginnings first. The search reads small
//! letters for large ones and plain letters for those with marks, and every
//! word that is written has to be in the name, in any order. So a sign the
//! board has not got, as the exclamation mark of *Kaboom!*, is left out, and what
//! stands on both sides of it is written as words of their own. The full stop is
//! there for *M.O.D.O.K.*, whose letters alone are in too many names. A name in
//! another script is found by its English one.

use bevy::prelude::*;

use super::Pads;
use super::shell::PadKeys;
use crate::Duel;
use crate::hud::palette::{DOCK_EDGE, DOCK_GROUND, DOCK_INK};
use crate::hud::{UiFonts, tf_bold};
use crate::shellkit::hands::Hands;
use crate::shellkit::tokens::z;
use crate::ui_button::{Clicks, UiButton};

/// The board of letters.
#[derive(Component)]
struct Board;

/// One of them; `None` takes the last one back.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Letter(Option<char>);

/// What can be written: two rows of letters, and one with the digits and signs
/// that are in names.
pub(crate) const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz ";
pub(crate) const SIGNS: &str = "1234567890-',.";

/// The side of a letter, a finger's width, so that it serves both.
const SIDE: f32 = 40.0;
const GAP: f32 = 4.0;
/// So many in a row, which a telephone has the width for.
const ACROSS: f32 = 14.0 * (SIDE + GAP) + 12.0;
/// How far the board stands above the shelf with the question.
const ABOVE: f32 = 132.0;

pub(super) fn install(app: &mut App) {
    app.add_message::<crate::ui_button::ButtonClick>()
        .add_systems(Update, (draw, write));
}

fn draw(
    duel: Option<Res<Duel>>,
    hands: Option<Res<Hands>>,
    pads: Res<Pads>,
    fonts: Option<Res<UiFonts>>,
    boards: Query<Entity, With<Board>>,
    mut commands: Commands,
) {
    let wanted = pads.at_table()
        && hands.is_some_and(|hands| hands.pad().is_some())
        && duel.is_some_and(|duel| duel.writes_into_a_chooser());
    if !wanted {
        for board in &boards {
            commands.entity(board).despawn();
        }
        return;
    }
    let Some(fonts) = fonts.filter(|_| boards.is_empty()) else {
        return;
    };
    let letters: Vec<Entity> = LETTERS
        .chars()
        .map(Some)
        .chain([None])
        .chain(SIGNS.chars().map(Some))
        .map(|letter| {
            let said = match letter {
                Some(' ') => "\u{2423}".to_string(),
                Some(letter) => letter.to_uppercase().to_string(),
                None => "\u{2190}".to_string(),
            };
            let text = commands
                .spawn((
                    Text::new(said),
                    tf_bold(&fonts, 16.0),
                    TextColor(DOCK_INK),
                    Pickable::IGNORE,
                ))
                .id();
            commands
                .spawn((
                    UiButton,
                    Letter(letter),
                    Node {
                        width: px(SIDE),
                        height: px(SIDE),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(px(1.0)),
                        border_radius: BorderRadius::all(px(6.0)),
                        ..default()
                    },
                    BorderColor::all(DOCK_EDGE),
                ))
                .add_child(text)
                .id()
        })
        .collect();
    let board = commands
        .spawn((
            Node {
                width: px(ACROSS),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(GAP),
                row_gap: px(GAP),
                padding: UiRect::all(px(6.0)),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(10.0)),
                ..default()
            },
            BackgroundColor(DOCK_GROUND.with_alpha(0.96)),
            BorderColor::all(DOCK_EDGE),
        ))
        .add_children(&letters)
        .id();
    commands
        .spawn((
            Board,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(ABOVE),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(z::POPOVER),
            Pickable::IGNORE,
        ))
        .add_child(board);
}

fn write(mut clicks: Clicks<Letter>, mut keys: ResMut<PadKeys>) {
    for Letter(letter) in clicks.read() {
        keys.write(letter);
    }
}
