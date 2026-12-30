//! Both rows during play and during the local general's attack.
use baylee_client_e2e::prelude::*;

fn pictures(client: &mut Client, moment: &str) -> Result<()> {
    for window in [
        Viewport::FULL_HD,
        Viewport::new("notebook", 1366, 768),
        Viewport::PHONE,
    ] {
        client.resize(window)?;
        client.hover(at(4., 4.))?;
        if window == Viewport::PHONE {
            client
                .devctl()
                .post("shell", &serde_json::json!({"input": "touch"}))?;
        }
        let screen = client.settled()?;
        ensure!(screen.at("/view/table/emperor/limited") == false);
        client.screenshot(&format!("{moment}-{}", window.name))?;
    }
    Ok(())
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e emperor"]
fn emperor_formation() {
    let launch = Launch::new()
        .lang("de")
        .viewport(Viewport::FULL_HD)
        .preference("reduce_motion", true.into())
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_GAME_TYPE", r#"{"Emperor":{}}"#)
        .env("BAYLEE_DEV_SEAT_BOARD", "Grizzly Bears;Forest;Mountain;Savannah Lions;1:Plains;1:Island;2:Forest;2:Wall of Wood;3:Plains;3:Wall of Swords;4:Mountain;4:Swamp;5:Swamp;5:Wall of Bone")
        .env("BAYLEE_DEV_SEAT_HAND", "Lightning Bolt;Giant Growth;Forest;Mountain;Plains;Savannah Lions;Hill Giant;1:Plains;2:Forest;3:Plains;4:Mountain;5:Swamp");
    e2e::run_with(launch, |client| {
        client.play_local_table(6)?;
        pictures(client, "table")?;
        client
            .devctl()
            .post("shell", &serde_json::json!({"input": "pointer"}))?;
        client.resize(Viewport::new("notebook", 1366, 768))?;
        for _ in 0..80 {
            let screen = client.wait_until("priority or attackers", |s| {
                !s.at("/interaction/pending/ChooseAttackers").is_null()
                    || (!s.at("/interaction/pending/Priority").is_null()
                        && s.control("Confirm").is_some())
            })?;
            if !screen.at("/interaction/pending/ChooseAttackers").is_null() {
                ensure!(screen.at("/view/table/emperor/defender") == 5);
                client.screenshot("choices-notebook")?;
                client.press("X")?;
                return pictures(client, "attack");
            }
            client.press("Space")?;
            client.wait_until("priority passed", |s| {
                s.at("/view/seq") != screen.at("/view/seq")
            })?;
        }
        bail!("the general was never asked for attackers")
    });
}
