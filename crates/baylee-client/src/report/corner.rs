//! The report button in the table's top-right corner (#309).
//!
//! The owner's: at the table the way to report a problem is a button of its
//! own, always in reach and over everything, the end screen included. The
//! game menu's row and `F8` stay; this is the one a player finds without
//! knowing either.
//!
//! A root of its own at [`G_CORNER`], so it is ordered against the other
//! roots and not inside the overlay: the end screen is a root over the
//! overlay, and a button that lived in the overlay would be under it. Its
//! square is [`crate::hud::report_corner`], and every panel that used to
//! reach the corner now stands under [`crate::hud::TOP_CLEAR`]; no seat's
//! place on the table reaches it (`camera_tests`).

use crate::ui_button::UiButton;
use bevy::prelude::*;

use super::ReportDesk;
use crate::ambience::Feel;
use crate::hud::{CORNER_BUTTON, EDGE, UiFonts, btn_radius, icon_tf, palette, stands_as_a_phone};
use crate::shellkit::InputClass;
use crate::{Duel, DuelPhase};

/// The button's root rung: over every root the table and the lobby draw
/// (the end screen at 1, the loading veil at 400, the arrival at 500) and
/// under the form it opens (1000).
pub(crate) const G_CORNER: i32 = 900;

/// A bug, from the shipped `fa-solid-900.ttf` (U+F188, "bug"): the mark for
/// "report a problem" a player has met elsewhere.
pub(crate) use baylee_client_kit::glyph::BUG;

/// The glyph's size in the square, the burger's.
const BUG_PT: f32 = 12.0;

/// The button.
#[derive(Component)]
pub(crate) struct ReportCorner;

/// Stands the button up while a table is up, playing or finished, and takes
/// it down otherwise: the lobby has its own button beside the music.
pub(super) fn keep_the_corner(
    mut commands: Commands,
    phase: Option<Res<State<DuelPhase>>>,
    fonts: Option<Res<UiFonts>>,
    standing: Query<Entity, With<ReportCorner>>,
    (duel, input): (Option<Res<Duel>>, Option<Res<InputClass>>),
) {
    // On a phone the menu stands in that corner, and it has the report's row.
    let menu = duel.is_some_and(|duel| stands_as_a_phone(&duel, input.as_deref()));
    let wanted = phase.is_some_and(|phase| match phase.get() {
        DuelPhase::Playing => !menu,
        DuelPhase::Finished => true,
        _ => false,
    });
    match (wanted, standing.iter().next()) {
        (true, None) => {
            if let Some(fonts) = fonts {
                spawn(&mut commands, &fonts);
            }
        }
        (false, Some(_)) => {
            for button in &standing {
                commands.entity(button).try_despawn();
            }
        }
        _ => {}
    }
}

fn spawn(commands: &mut Commands, fonts: &UiFonts) {
    let ground = palette::DIALOG;
    commands
        .spawn((
            ReportCorner,
            Node {
                position_type: PositionType::Absolute,
                right: px(EDGE),
                top: px(EDGE),
                width: px(CORNER_BUTTON),
                height: px(CORNER_BUTTON),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(palette::DIALOG_LINE),
            crate::shellkit::surfaces::elevation_control(),
            UiButton,
            Feel::new(ground),
            crate::ambience::FeelShadow,
            GlobalZIndex(G_CORNER),
            children![(
                Text::new(BUG.to_string()),
                icon_tf(fonts, BUG_PT),
                TextColor(palette::DIALOG_SOFT),
                Pickable::IGNORE,
            )],
        ))
        .observe(pressed);
}

/// Opens the form, as `F8` and the menu's row do.
fn pressed(mut click: On<PointerClick>, mut desk: ResMut<ReportDesk>) {
    click.propagate(false);
    desk.asked = true;
}
