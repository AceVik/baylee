//! Offline board, tray and sideboard at the editor's target sizes.
use baylee_client_e2e::prelude::*;
use serde_json::json;

#[test]
#[ignore = "opens a client window: cargo dev e2e deck_board"]
fn deck_board() {
    e2e::run(|client| {
        client.play_offline()?;
        for (kind, main, side) in [
            ("commander", 100, 0),
            ("constructed", 60, 15),
            ("large", 250, 0),
        ] {
            let reply = client.devctl().post_within(
                "seed",
                &json!({"deck_board":kind}),
                std::time::Duration::from_secs(60),
            )?;
            ensure!(reply["main"] == main && reply["side"] == side, "{reply}");
            client.resize(Viewport::new("desk", 1600, 900))?;
            client.wait_until("the board cards", |s| {
                s.state()["account"]["builder"]["board"] == true
                    && s.controls()
                        .iter()
                        .filter(|c| c.press.starts_with("Build(Board(Select("))
                        .count()
                        >= if side == 0 { main } else { 15 }
            })?;
            client.settled()?;
            client.screenshot(&format!("board-{kind}"))?;
            if kind == "commander" {
                client.click(press("Build(FocusBuild(DeckSearch))"))?;
                client.type_text("t:land")?;
                client.wait_until("deck hits", |s| {
                    s.controls().iter().any(|c| c.press == "Build(Board(Next))")
                })?;
                client.press("Enter")?;
                client.settled()?;
                client.screenshot("board-find")?;
                client.press("Escape")?;
            }
            if kind == "constructed" {
                client.click(press("Build(Board(Side))"))?;
                client.wait_until("open sideboard", |s| {
                    s.state()["account"]["builder"]["side_open"] == true
                        && s.controls()
                            .iter()
                            .filter(|c| c.press.starts_with("Build(Board(Select(Card { zone: Side"))
                            .count()
                            == 15
                })?;
                client.settled()?;
                client.screenshot("board-side")?;
                client.click(press("Build(Board(Side))"))?;
                client.click(press("Build(Board(Tray))"))?;
                client.wait_until("card tray", |s| {
                    s.state()["account"]["builder"]["tray"] == true
                        && s.controls()
                            .iter()
                            .any(|c| c.press.starts_with("Build(AddFromPool("))
                })?;
                for view in [
                    Viewport::LAPTOP,
                    Viewport::PHONE,
                    Viewport::new("landscape", 915, 412),
                ] {
                    client.resize(view)?;
                    client.settled()?;
                    client.screenshot(&format!("board-tray-{}", view.spelled()))?;
                }
                client.click(press("Build(Board(View(false)))"))?;
                client.wait_until("the list", |s| {
                    s.state()["account"]["builder"]["board"] == false
                })?;
                client.click(press("Build(Board(View(true)))"))?;
                client.wait_until("same deck on return", |s| {
                    let b = &s.state()["account"]["builder"];
                    b["board"] == true && b["main"] == 60 && b["side"] == 15
                })?;
            }
        }
        Ok(())
    });
}
