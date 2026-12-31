//! The allied primary sees the team across from the solo player.
use baylee_client_e2e::prelude::*;
use std::time::Duration;

#[test]
#[ignore = "opens a client window for the offline Archenemy sweep"]
fn archenemy() {
    let launch = Launch::new().lang("de").viewport(Viewport::FULL_HD)
        .preference("reduce_motion",true.into())
        .env("BAYLEE_DEV_SEED","4242")
        .env("BAYLEE_DEV_SEAT_BOARD","0:Forest;0:Forest;0:Grizzly Bears;1:Plains;1:Savannah Lions;2:Forest;2:Llanowar Elves;3:Mountain;3:Mountain;3:Hill Giant");
    e2e::run_with(launch, |client| {
        client.play_offline()?;
        client.click(press("Play(CreateTable)"))?;
        client.click(press("Play(Players(4))"))?;
        client.click(press("Play(Kind(Archenemy))"))?;
        client.click(press("Play(Answer(Boss, 3))"))?;
        client.settled()?;
        client.screenshot("settings")?;
        client.click(press("Play(Open)"))?;
        client.wait_until("the four chairs", |s| {
            s.control("Room(Inspect(3))").is_some() && s.shows("Erzfeind")
        })?;
        client.screenshot("room")?;
        client.click(press("Room(StartRoom(0))"))?;
        client.wait_for("opening hand", Duration::from_secs(90), |s| {
            s.in_duel() && s.at_rest() && s.control("Keep").is_some()
        })?;
        client.press("K")?;
        client.wait_for("the first decision", Duration::from_secs(60), |s| {
            s.at("/phase") == "Playing"
                && !s.flag("/arrangement/moving")
                && s.control("Keep").is_none()
        })?;
        for _ in 0..32 {
            let s = client.wait_until("our turn or a decision", |s| {
                s.at("/view/active") == s.at("/view/seat")
                    || !s.at("/interaction/pending").is_null()
            })?;
            if s.at("/view/active") == s.at("/view/seat") {
                break;
            }
            if s.control("Confirm").is_some() && s.shows("Keine Aktion vor dem ersten Zug") {
                client.click(press("Confirm"))?;
            } else if s.control("DeclareNothing").is_some() {
                client.screenshot("defence")?;
                client.click(press("DeclareNothing"))?;
            } else {
                client.press(Key::named("Tab").shift())?;
            }
            client.wait_until("the next step of the Archenemy's turn", |next| {
                next.at("/view/seq") != s.at("/view/seq")
            })?;
        }
        let table = client.settled()?;
        anyhow::ensure!(
            table.at("/view/active") == table.at("/view/seat"),
            "no shared turn"
        );
        let mut sheet = image::RgbImage::new(960, 1540);
        for (size, name, y) in [
            (Viewport::FULL_HD, "desktop", 0),
            (Viewport::new("notebook", 1366, 768), "notebook", 550),
            (Viewport::PHONE, "phone", 1100),
        ] {
            if y != 0 {
                client.resize(size)?;
            }
            client.press("H")?;
            client.hover(at(6., 6.))?;
            client.wait_for("the whole table", Duration::from_secs(40), |s| {
                !s.flag("/arrangement/moving")
                    && s.at("/arrangement/interest").is_null()
                    && s.at_rest()
            })?;
            let path = client.screenshot(name)?;
            let shot = image::open(path)?.thumbnail(960, 540).into_rgb8();
            image::imageops::replace(&mut sheet, &shot, 0, y);
        }
        sheet.save(client.dir().join("overview.png"))?;
        Ok(())
    });
}
