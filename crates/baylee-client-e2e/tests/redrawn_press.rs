//! A press outlives a redraw of what it landed on (`docs/client/front.md`
//! §"One click is one press"), with real picking: the button goes down on an
//! entry of the waiting room's menu, the room is drawn anew, and the button
//! comes up over the entry that stands there now.

use baylee_client_e2e::prelude::*;
use serde_json::json;

const MENU: &str = "Shared(OpenMenu(Seat(3)))";
/// The menu's entry that opens the chair's starting position.
const ENTRY: &str = "Room(RoomSetup(3))";

#[test]
#[ignore = "opens a client window: cargo dev e2e redrawn_entry"]
fn a_redrawn_entry_of_a_seat_menu_takes_the_press_it_was_given() {
    e2e::run(|client| {
        client.play_offline()?;
        client.click(press("Play(CreateTable)"))?;
        client.click(press("Play(Open)"))?;
        client.wait_until("a room of four", |s| s.control(MENU).is_some())?;
        client.click(press(MENU))?;
        client.wait_until("the menu of the last chair", |s| s.control(ENTRY).is_some())?;
        let (x, y) = client.locate(&press(ENTRY))?.centre();
        client.devctl().post(
            "pointer",
            &json!({"x": x, "y": y, "button": "left", "hold": true}),
        )?;
        // A window of another size draws the whole room anew. The room's rings
        // breathe, so nothing here waits for the screen to come to rest.
        let size = Viewport::new("a little higher", 1440, 916);
        client.devctl().post(
            "window",
            &json!({"width": size.width, "height": size.height}),
        )?;
        let drawn = client.wait_until("the room at that size", |s| s.is_at(size))?;
        ensure!(drawn.control(ENTRY).is_some(), "the menu is still open");
        client.devctl().post("pointer", &json!({"release": true}))?;
        client.wait_until("the last chair's starting position", |s| {
            s.control(ENTRY).is_none() && s.control("Shared(Focus(RoomBoard(3)))").is_some()
        })?;
        Ok(())
    });
}
