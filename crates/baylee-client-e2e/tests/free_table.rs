//! The free table (the owner, 16.12.2026: every board moved, turned and
//! sized by the player), in the real client at two, four and five seats:
//! the first switch changes nothing on the table, the pointer moves, turns
//! and sizes boards only while arranging, a land played lands on a moved
//! board and an attack is aimed at a moved opponent. And at eight seats at
//! 1280 and 1708 wide and a duel at 1024 × 640, where a button beside the
//! pill once pushed the table down: the first switch, and the arranging
//! started from the menu's last row.
//!
//! `cargo dev e2e free_table`; the shots are under `target/e2e/<run>/`, and
//! copied to `BAYLEE_FREE_SHOTS/<n>-seats[-<window>]/` when that is set.
use baylee_client_e2e::prelude::*;
use serde_json::Value;
use std::time::Duration;

/// One board's frame as `/state.arrangement.free.frames` reports it.
#[derive(Clone, Copy, Debug)]
struct Frame {
    board: u64,
    corners: [(f32, f32); 4],
    knob: (f32, f32),
    middle: (f32, f32),
}

fn point(v: &Value) -> (f32, f32) {
    let x = v.get(0).and_then(Value::as_f64).unwrap_or_default();
    let y = v.get(1).and_then(Value::as_f64).unwrap_or_default();
    (x as f32, y as f32)
}

fn frame_of(f: &Value) -> Frame {
    let corners = f.get("corners").and_then(Value::as_array);
    let corner = |i: usize| corners.and_then(|c| c.get(i)).map_or((0.0, 0.0), point);
    Frame {
        board: f.get("board").and_then(Value::as_u64).unwrap_or_default(),
        corners: [corner(0), corner(1), corner(2), corner(3)],
        knob: f.get("knob").map_or((0.0, 0.0), point),
        middle: f.get("middle").map_or((0.0, 0.0), point),
    }
}

fn frames(screen: &Screen) -> Vec<Frame> {
    screen
        .at("/arrangement/free/frames")
        .as_array()
        .map_or_else(Vec::new, |all| all.iter().map(frame_of).collect())
}

fn frame(screen: &Screen, board: u64) -> Result<Frame> {
    frames(screen)
        .into_iter()
        .find(|f| f.board == board)
        .ok_or_else(|| anyhow::anyhow!("no frame for board {board}"))
}

/// Whether `(x, y)` lies inside the frame's four corners: on one side of
/// every edge.
fn inside(frame: &Frame, (x, y): (f32, f32)) -> bool {
    let c = frame.corners;
    let sides: Vec<bool> = (0..4)
        .map(|i| {
            let (ax, ay) = c[i];
            let (bx, by) = c[(i + 1) % 4];
            (bx - ax) * (y - ay) - (by - ay) * (x - ax) > 0.0
        })
        .collect();
    sides.iter().all(|s| *s) || sides.iter().all(|s| !*s)
}

/// Whether `(x, y)` lies inside the frame or within `margin` of its edges:
/// where a board's plate stands, just off its hearth edge.
fn near_frame(frame: &Frame, (x, y): (f32, f32), margin: f32) -> bool {
    let c = frame.corners;
    inside(frame, (x, y))
        || (0..4).any(|i| {
            let (ax, ay) = c[i];
            let (bx, by) = c[(i + 1) % 4];
            let (ex, ey) = (bx - ax, by - ay);
            let t = (((x - ax) * ex + (y - ay) * ey) / ex.mul_add(ex, ey * ey).max(1e-3))
                .clamp(0.0, 1.0);
            let (px, py) = (ax + ex * t, ay + ey * t);
            (x - px).hypot(y - py) <= margin
        })
}

/// The seat my first attacker is aimed at, from `/interaction/assignments`
/// (`Defender(Player(PlayerId(n)))`).
fn defended(screen: &Screen) -> Option<u64> {
    let at = screen.at("/interaction/assignments/0/at").as_str()?;
    at.chars()
        .filter(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .ok()
}

/// The arrangement menu stands whole in the window: below `SHORT_WINDOW`
/// it leaves its descriptions out, and above it they have to fit.
fn the_menu_fits(screen: &Screen) -> Result<()> {
    let panel = screen.at("/arrangement/panel");
    let n = |k: &str| panel.get(k).and_then(Value::as_f64).unwrap_or_default() as f32;
    let (top, height) = (n("y"), n("h"));
    let window = screen.window();
    ensure!(height > 0.0, "the menu is drawn: {panel}");
    eprintln!(
        "the menu: {height:.0} px tall from {top:.0}, in a window {:.0} tall",
        window.h
    );
    ensure!(
        top + height <= window.h,
        "the menu runs {:.0} px past the window's bottom",
        top + height - window.h
    );
    Ok(())
}

/// The placement kept for a board, `(x, y, turn, scale)`, if any.
fn placed(screen: &Screen, board: u64) -> Option<(i64, i64, i64, i64)> {
    screen
        .at("/arrangement/free/boards")
        .as_array()?
        .iter()
        .find(|b| b.get("board").and_then(Value::as_u64) == Some(board))
        .map(|b| {
            let n = |k: &str| b.get(k).and_then(Value::as_i64).unwrap_or_default();
            (n("x"), n("y"), n("turn"), n("scale"))
        })
}

/// Where every card on the table is drawn, by object.
fn table_cards(screen: &Screen) -> Vec<(u64, (f32, f32))> {
    let mut out: Vec<(u64, (f32, f32))> = screen
        .cards_in("table")
        .map(|c| (c.object, c.rect.centre()))
        .collect();
    out.sort_by_key(|(o, _)| *o);
    out
}

/// A drag from `from` to `to` through the harness's held pointer, and the
/// table at rest after it.
fn drag(client: &Client, from: (f32, f32), to: (f32, f32)) -> Result<Screen> {
    client.drag(at(from.0, from.1), at(to.0, to.1))?;
    client.wait_for("the board at rest", Duration::from_secs(20), |s| {
        s.at("/arrangement/free/holding").is_null() && !s.flag("/arrangement/moving")
    })
}

/// The point `degrees` round `centre` from `from`, clockwise on the screen.
fn round(centre: (f32, f32), from: (f32, f32), degrees: f32) -> (f32, f32) {
    let (s, c) = degrees.to_radians().sin_cos();
    let (dx, dy) = (from.0 - centre.0, from.1 - centre.1);
    (centre.0 + dx * c - dy * s, centre.1 + dx * s + dy * c)
}

/// `t` of the way from `a` to `b`.
fn lerp(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn copy_shots(client: &Client, name: &str) {
    let Some(to) = std::env::var_os("BAYLEE_FREE_SHOTS") else {
        return;
    };
    let to = std::path::PathBuf::from(to).join(name);
    let _ = std::fs::create_dir_all(&to);
    if let Ok(entries) = std::fs::read_dir(client.dir()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "png")
                && let Some(name) = path.file_name()
            {
                let _ = std::fs::copy(&path, to.join(name));
            }
        }
    }
}

/// A table of `seats` in a `viewport` window: my Forests, Bears and Elves,
/// a Mountain and a creature at every other seat, and a hand to play from.
fn launch(seats: usize, viewport: Viewport) -> Launch {
    let theirs = ["Hill Giant", "Gray Ogre", "Serra Angel", "Savannah Lions"];
    let mut board: Vec<String> = [
        "Forest",
        "Forest",
        "Forest",
        "Grizzly Bears",
        "Llanowar Elves",
    ]
    .iter()
    .map(|c| format!("0:{c}"))
    .collect();
    for seat in 1..seats {
        board.push(format!("{seat}:Mountain"));
        board.push(format!("{seat}:{}", theirs[(seat - 1) % theirs.len()]));
    }
    Launch::new()
        .lang("de")
        .viewport(viewport)
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", &board.join(";"))
        .env(
            "BAYLEE_DEV_SEAT_HAND",
            "0:Forest;0:Plains;0:Craw Wurm;0:Savannah Lions;0:Mountain;0:Island;0:Swamp",
        )
}

fn free_table(seats: usize) {
    e2e::run_with(launch(seats, Viewport::LAPTOP), |client| {
        let result = arrange(client, seats);
        copy_shots(client, &format!("{seats}-seats"));
        result
    });
}

/// The first switch in a window where a button beside the pill once pushed
/// the free table's home down: nothing on the table moves, the menu's last
/// row starts the arranging, the bar stands over the hand and `M` ends it.
fn first_switch(seats: usize, viewport: Viewport) {
    e2e::run_with(launch(seats, viewport), |client| {
        let result = switch_and_arrange_from_the_menu(client, seats);
        copy_shots(client, &format!("{seats}-seats-{}", viewport.name));
        result
    });
}

fn switch_and_arrange_from_the_menu(client: &mut Client, seats: usize) -> Result<()> {
    sit_down(client, seats)?;
    switch_to_free(client)?;
    // The menu opens on the free table's row; past *remember* is
    // *arrange boards*.
    client.press("P")?;
    client.wait_until("the menu", |s| !s.at("/arrangement/menu").is_null())?;
    client.press("ArrowDown")?;
    client.press("ArrowDown")?;
    the_menu_fits(&client.settled()?)?;
    client.screenshot("menu-arrange-row")?;
    client.press("Enter")?;
    client.wait_until("the frames", |s| {
        s.flag("/arrangement/free/arranging")
            && s.at("/arrangement/menu").is_null()
            && frames(s).len() == seats
    })?;
    client.screenshot("arranging")?;
    client.press("M")?;
    client.wait_until("arranging done", |s| !s.flag("/arrangement/free/arranging"))?;
    Ok(())
}

fn arrange(client: &mut Client, seats: usize) -> Result<()> {
    sit_down(client, seats)?;
    let ring = switch_to_free(client)?;
    a_drag_while_playing_moves_nothing(client, &ring)?;
    let kept = arrange_the_boards(client, seats)?;
    // The board attacked: the one across at a duel; from four seats the
    // moved flank, which is not the defender the question starts on.
    let aimed = if seats == 2 { 1 } else { 3 };
    let (mine, across) = done(client, &kept, aimed)?;
    play_and_attack(client, &mine, &across)
}

/// To the table after the opening hand, the ring in effect.
fn sit_down(client: &mut Client, seats: usize) -> Result<()> {
    if seats == 2 {
        client.play_the_house()?;
    } else {
        client.play_offline()?;
        client.click(press("Play(CreateTable)"))?;
        client.click(press(format!("Play(Players({seats}))")))?;
        client.click(press("Play(Open)"))?;
        let last = format!("Room(Inspect({}))", seats - 1);
        client.wait_until("all requested chairs", |s| s.control(&last).is_some())?;
        client.click(press("Room(StartRoom(0))"))?;
        client.wait_for("the opening hand", Duration::from_secs(120), |s| {
            s.in_duel() && s.at_rest() && s.control("Keep").is_some()
        })?;
    }
    client.press("K")?;
    client.wait_for(
        "the table after the opening hand",
        Duration::from_secs(60),
        |s| {
            s.in_duel()
                && s.control("Keep").is_none()
                && !s.flag("/arrangement/moving")
                && s.at("/arrangement/seats").as_u64() == Some(seats as u64)
        },
    )?;
    Ok(())
}

/// The free table, by the menu's ninth row: nothing on the table moves.
fn switch_to_free(client: &mut Client) -> Result<Screen> {
    let ring = client.settled()?;
    ensure!(ring.at("/arrangement/current") == "ring", "the ring first");
    client.screenshot("ring")?;
    client.press("P")?;
    client.wait_until("the menu", |s| !s.at("/arrangement/menu").is_null())?;
    the_menu_fits(&client.settled()?)?;
    client.screenshot("menu")?;
    client.press("Digit9")?;
    // Not `/arrangement/moving`: a flyer's drift never ends, and at eight
    // seats two Serra Angels keep it up; the settled screen below is the
    // table at rest.
    client.wait_for("the free table", Duration::from_secs(20), |s| {
        s.at("/arrangement/current") == "free"
    })?;
    std::thread::sleep(Duration::from_millis(1200));
    let free = client.settled()?;
    let (before, after) = (table_cards(&ring), table_cards(&free));
    ensure!(
        before.len() == after.len(),
        "the same cards: {before:?} / {after:?}"
    );
    // Nothing on screen moves: the camera's home is the ring's at every seat
    // count (`free::tests::the_free_table_s_home_is_the_ring_s`), once it
    // has settled.
    let mut most = 0.0f32;
    for ((a, pa), (b, pb)) in before.iter().zip(&after) {
        ensure!(a == b, "the same cards: {before:?} / {after:?}");
        let moved = (pa.0 - pb.0).hypot(pa.1 - pb.1);
        most = most.max(moved);
        ensure!(
            moved < 1.5,
            "card {a} moved on the first switch: {pa:?} -> {pb:?}"
        );
    }
    eprintln!("the first switch moved no card more than {most:.1} px");
    client.screenshot("free-untouched")?;
    Ok(ring)
}

/// Playing, a drag over a board moves nothing.
fn a_drag_while_playing_moves_nothing(client: &Client, ring: &Screen) -> Result<()> {
    let bears = ring
        .cards_in("table")
        .find(|c| c.name == "Grizzly Bears")
        .map(|c| c.rect.centre())
        .ok_or_else(|| anyhow::anyhow!("my Bears on the table"))?;
    client.drag(
        at(bears.0 + 30.0, bears.1 - 4.0),
        at(bears.0 + 110.0, bears.1 - 60.0),
    )?;
    let still = client.settled()?;
    ensure!(
        still
            .at("/arrangement/free/boards")
            .as_array()
            .is_none_or(Vec::is_empty),
        "a drag while playing placed a board"
    );
    Ok(())
}

/// Arranging: the board across moved, turned and sized; mine moved and
/// turned; at four and five seats a flank sized down and another moved.
/// Answers the frames as they stood when the hands let go.
fn arrange_the_boards(client: &mut Client, seats: usize) -> Result<Vec<Frame>> {
    client.press("M")?;
    let arranging = client.wait_until("the frames", |s| {
        s.flag("/arrangement/free/arranging") && frames(s).len() == seats
    })?;
    client.screenshot("arranging")?;

    let across = frame(&arranging, 1)?;
    let moved = drag(
        client,
        across.middle,
        (across.middle.0 + 70.0, across.middle.1 + 30.0),
    )?;
    ensure!(
        placed(&moved, 1).is_some_and(|p| p.0 != 0 || p.1 != 0),
        "board 1 moved"
    );
    let across = frame(&moved, 1)?;
    let turned = drag(client, across.knob, round(across.middle, across.knob, 20.0))?;
    ensure!(
        placed(&turned, 1).is_some_and(|p| p.2 != 0),
        "board 1 turned"
    );
    let across = frame(&turned, 1)?;
    let far = across.corners[2];
    let sized = drag(client, far, lerp(across.middle, far, 1.15))?;
    ensure!(
        placed(&sized, 1).is_some_and(|p| p.3 > 1050),
        "board 1 grew"
    );

    let mine = frame(&sized, 0)?;
    let raised = drag(
        client,
        mine.middle,
        (mine.middle.0 - 40.0, mine.middle.1 - 50.0),
    )?;
    let mine = frame(&raised, 0)?;
    let mut last = drag(client, mine.knob, round(mine.middle, mine.knob, -12.0))?;
    ensure!(
        placed(&last, 0).is_some_and(|p| p.2 != 0),
        "my board turned"
    );

    if seats >= 4 {
        let flank = frame(&last, 2)?;
        let far = flank.corners[2];
        last = drag(client, far, lerp(flank.middle, far, 0.8))?;
        ensure!(
            placed(&last, 2).is_some_and(|p| p.3 < 1000),
            "board 2 shrank"
        );
        let flank = frame(&last, 3)?;
        last = drag(
            client,
            flank.middle,
            (flank.middle.0 - 60.0, flank.middle.1 + 40.0),
        )?;
    }
    client.screenshot("arranged-frames")?;
    Ok(frames(&last))
}

/// Done: the frames go, the table plays, my creatures on my moved board.
fn done(client: &mut Client, kept: &[Frame], aimed: u64) -> Result<(Frame, Frame)> {
    client.press("M")?;
    let after = client.wait_until("arranging done", |s| {
        !s.flag("/arrangement/free/arranging") && !s.flag("/arrangement/moving")
    })?;
    ensure!(frames(&after).is_empty(), "the frames went");
    client.screenshot("arranged")?;
    let of = |board: u64| {
        kept.iter()
            .find(|f| f.board == board)
            .copied()
            .ok_or_else(|| anyhow::anyhow!("no frame kept for board {board}"))
    };
    let (mine, across) = (of(0)?, of(aimed)?);
    for card in after.cards_in("table") {
        if card.name == "Grizzly Bears" {
            ensure!(
                inside(&mine, card.rect.centre()),
                "my Bears at {:?} off my moved board",
                card.rect.centre()
            );
        }
    }
    Ok((mine, across))
}

/// To my own turn's main phase, asked.
fn to_my_main_phase(client: &Client) -> Result<()> {
    for _ in 0..16 {
        let s = client.settled()?;
        let my_turn = s.at("/view/active") == s.at("/view/seat");
        let main = s
            .at("/view/step")
            .as_str()
            .is_some_and(|step| step.contains("Main"));
        if my_turn && main && !s.at("/interaction/pending/Priority").is_null() {
            return Ok(());
        }
        if my_turn {
            client.press("Space")?;
        } else {
            client.press(Key::named("Tab").shift())?;
        }
        std::thread::sleep(Duration::from_millis(600));
    }
    bail!("never reached my main phase")
}

/// A land played onto my moved board, then an attack at the moved board
/// across, its plate aimed at.
fn play_and_attack(client: &mut Client, mine: &Frame, across: &Frame) -> Result<()> {
    to_my_main_phase(client)?;
    let forests = |s: &Screen| -> u64 {
        s.cards_in("table")
            .filter(|c| c.name == "Forest")
            .map(|c| c.count)
            .sum()
    };
    let before = forests(&client.settled()?);
    client.click(in_hand("Forest"))?;
    let played = client.wait_for("the Forest on my board", Duration::from_secs(20), |s| {
        forests(s) > before && !s.flag("/arrangement/moving")
    })?;
    for card in played.cards_in("table").filter(|c| c.name == "Forest") {
        ensure!(
            inside(mine, card.rect.centre()),
            "a Forest at {:?} off my moved board",
            card.rect.centre()
        );
    }
    client.screenshot("land-on-moved-board")?;

    for _ in 0..8 {
        if !client
            .settled()?
            .at("/interaction/pending/ChooseAttackers")
            .is_null()
        {
            break;
        }
        client.press("Tab")?;
        std::thread::sleep(Duration::from_millis(600));
    }
    client.wait_until("the attack question", |s| {
        !s.at("/interaction/pending/ChooseAttackers").is_null()
    })?;
    // The question's sheet folded to its pill: the table answers again.
    client.press("X")?;
    std::thread::sleep(Duration::from_millis(600));
    client.click(card("Grizzly Bears"))?;
    client.wait_until("the Bears attacking", |s| {
        s.at("/interaction/assignments")
            .as_array()
            .is_some_and(|a| !a.is_empty())
    })?;
    // The board aimed at: its plate, which stands on that board's hearth
    // edge wherever the board was moved.
    let screen = client.settled()?;
    let plate = screen
        .at("/plates")
        .as_array()
        .and_then(|plates| {
            plates.iter().find(|p| {
                p.get("seat").and_then(Value::as_u64) == Some(across.board)
                    && p.get("shown").and_then(Value::as_bool) == Some(true)
            })
        })
        .and_then(|p| {
            let r = p.get("rect")?.as_array()?;
            let n = |i: usize| r.get(i).and_then(Value::as_f64).unwrap_or_default() as f32;
            Some((n(0) + n(2) * 0.5, n(1) + n(3) * 0.5))
        })
        .ok_or_else(|| anyhow::anyhow!("no plate shown for board {}", across.board))?;
    ensure!(
        near_frame(across, plate, 40.0),
        "board {}'s plate at {plate:?} is not by its moved board",
        across.board
    );
    client.click(at(plate.0, plate.1))?;
    let aimed = client.wait_until("the Bears aimed at the moved board", |s| {
        defended(s) == Some(across.board)
    })?;
    ensure!(defended(&aimed) == Some(across.board), "the defender");
    std::thread::sleep(Duration::from_millis(800));
    client.screenshot("attack-at-moved-board")?;
    client.press("Space")?;
    client.wait_for("the attack declared", Duration::from_secs(20), |s| {
        s.at("/interaction/pending/ChooseAttackers").is_null()
    })?;
    std::thread::sleep(Duration::from_millis(800));
    client.screenshot("attack-declared")?;
    Ok(())
}

#[test]
#[ignore = "opens a client window: cargo dev e2e free_table"]
fn free_table_2_seats() {
    free_table(2);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e free_table"]
fn free_table_4_seats() {
    free_table(4);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e free_table"]
fn free_table_5_seats() {
    free_table(5);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e free_table"]
fn free_table_8_seats_at_1280() {
    first_switch(8, Viewport::new("1280x800", 1280, 800));
}

#[test]
#[ignore = "opens a client window: cargo dev e2e free_table"]
fn free_table_8_seats_at_1708() {
    first_switch(8, Viewport::new("1708x1028", 1708, 1028));
}

#[test]
#[ignore = "opens a client window: cargo dev e2e free_table"]
fn free_table_duel_at_1024() {
    first_switch(2, Viewport::new("1024x640", 1024, 640));
}

#[test]
#[ignore = "opens a client window: cargo dev e2e free_table"]
fn free_table_8_seats_at_1280x860() {
    // The shortest window the menu keeps its descriptions in, at the seat
    // count that greys the most rows (each a line longer for its reason).
    first_switch(8, Viewport::new("1280x860", 1280, 860));
}
