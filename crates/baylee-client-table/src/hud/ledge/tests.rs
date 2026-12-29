use super::*;

/// The ledge's source as one text, as `ledge.rs` was before it was split:
/// every file of it, `ledge.rs` itself last, so a scan that stops at its
/// `#[cfg(test)]` still reads all of them.
const SOURCE: &str = concat!(
    include_str!("shelf.rs"),
    include_str!("sync.rs"),
    include_str!("answers.rs"),
    include_str!("buttons.rs"),
    include_str!("clock.rs"),
    include_str!("../ledge.rs"),
);

/// What the shelf's two ends take of a window: the hand's sort buttons, and
/// the switches with every door a Tower duel has beside them. The AI log's is
/// left out: it stands in a debug build alone.
pub(super) fn both_ends(window_w: i32, controls: Controls, chat: bool) -> (f32, f32) {
    let orders = tools::orders(&Duel::default(), window_w, controls);
    let doors = tray::Doors {
        switches: true,
        ai_log: false,
        chat,
        tower: true,
        ..default()
    };
    let doors = doors.sized(controls, window_w);
    (
        tools::reserved(orders.len(), controls),
        doors.reserved(controls),
    )
}

/// What a finger's tray has between them, for none to all of the doors that
/// come and go: the chat's, the Tower's and the AI log's.
#[allow(clippy::cast_precision_loss)] // logical window width
pub(super) fn finger_rooms(window_w: i32, controls: Controls) -> [controls::Room; 4] {
    let left = tools::reserved(1, controls);
    [0, 1, 2, 3].map(|more| {
        let doors = tray::Doors {
            switches: true,
            chat: more > 0,
            tower: more > 1,
            ai_log: more > 2,
            ..default()
        };
        let right = doors.sized(controls, window_w).reserved(controls);
        controls::Room::between(left, right, window_w as f32)
    })
}

mod answer_tests;
mod button_tests;
mod fit_tests;
mod icon_tests;
mod phone_tests;
mod run_tests;
mod shelf_tests;
mod switch_tests;
mod table;
