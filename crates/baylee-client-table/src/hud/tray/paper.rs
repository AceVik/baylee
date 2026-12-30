//! A common heading for looking through zones, reveals and notes.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::browser::frame::Frame;

pub(in crate::hud) use super::{
    footer::{Segment, view_segment},
    text::round_button,
};

pub(in crate::hud) const PIN: char = '\u{f08d}';
pub(in crate::hud) const GAP: f32 = HEAD_BTN_GAP;
pub(in crate::hud) const RADIUS: f32 = TRAY_RADIUS;

pub(in crate::hud) const fn button_side(phone: bool) -> f32 {
    if phone {
        crate::shellkit::phone::CONTROL
    } else {
        HEAD_BTN
    }
}

pub(in crate::hud) fn head(
    commands: &mut Commands,
    painted: bool,
    phone: bool,
) -> (Entity, Entity) {
    let head = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                border: UiRect::bottom(px(1)),
                border_radius: BorderRadius::top(px(TRAY_HEAD_R)),
                flex_shrink: 0.0,
                ..default()
            },
            // The picture behind it is the head's own ground.
            BackgroundColor(if painted {
                Color::NONE
            } else {
                palette::DIALOG_LIT
            }),
            BorderColor::all(Color::NONE),
            Pickable::IGNORE,
        ))
        .id();
    let row = commands
        .spawn((Node {
            width: percent(100),
            min_height: px(if phone {
                crate::shellkit::phone::CONTROL + 2.0
            } else {
                Frame::HEAD - 1.0
            }),
            align_items: AlignItems::Center,
            column_gap: px(air(12.0)),
            padding: UiRect::horizontal(px(air(TRAY_SIDE))),
            ..default()
        },))
        .id();
    (head, row)
}
