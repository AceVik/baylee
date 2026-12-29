//! The letters a controller writes with where a question is a name: a card's
//! or a creature type's. They are drawn while a controller is in hand and such
//! a question stands, and each is a control like any other on the table. The
//! rows of the question narrow with every letter, so three or four will do.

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

/// What can be written. Names in the languages of the cards have marks above
/// their letters, and the search finds them without.
const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz ";

/// The side of a letter, a finger's width, so that it serves both.
const SIDE: f32 = 40.0;
const GAP: f32 = 4.0;
/// Two rows of them, which a telephone has the width for.
const ACROSS: f32 = 14.0 * (SIDE + GAP) + 12.0;
/// How far the board stands above the shelf with the question.
const ABOVE: f32 = 132.0;

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, (draw, write));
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
