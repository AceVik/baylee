//! A compulsory block at the real table. The Unicorn requires every able
//! creature to block and the Wall cannot tap itself by attacking first.
//! The declaration shots wait for decisions held by the local player.
//! The contact shot runs in slow motion from the actual damage event.

use baylee_client_e2e::prelude::*;
use std::time::Duration;

const ATTACKER: &str = "Prized Unicorn";
const BLOCKER: &str = "Wall of Swords";

fn launch() -> Launch {
    Launch::new()
        .lang("de")
        .viewport(Viewport::FULL_HD)
        .preference("reduce_motion", false.into())
        .env("BAYLEE_DEV_SEED", "4242")
        .env(
            "BAYLEE_DEV_SEAT_BOARD",
            &format!("Forest;Forest;{ATTACKER};Craw Wurm;Grizzly Bears;1:Plains;1:{BLOCKER}"),
        )
        .env(
            "BAYLEE_DEV_SEAT_HAND",
            "Giant Growth;Forest;Craw Wurm;Plains;Grizzly Bears;Island;Swamp;1:Plains;1:Plains;1:Plains",
        )
}

fn priority(s: &Screen) -> bool {
    !s.at("/interaction/pending/Priority").is_null() && s.control("Confirm").is_some()
}

fn to_attack(client: &Client) -> Result<()> {
    client.play_the_house()?;
    client.wait_until("the opening hand", |s| s.control("Keep").is_some())?;
    client.press("K")?;
    for _ in 0..24 {
        let before = client.wait_until("priority or attacker declaration", |s| {
            priority(s) || !s.at("/interaction/pending/ChooseAttackers").is_null()
        })?;
        if !before.at("/interaction/pending/ChooseAttackers").is_null() {
            return Ok(());
        }
        client.press("Space")?;
        client.wait_until("the next priority stop", |s| {
            s.at("/view/seq") != before.at("/view/seq")
                || s.at("/view/step") != before.at("/view/step")
                || s.at("/view/turn") != before.at("/view/turn")
        })?;
    }
    bail!("never reached the Unicorn's attack")
}

fn photograph(client: &mut Client, name: &str) -> Result<()> {
    client.hover(at(95.0, 120.0))?;
    let screen = client.settled()?;
    for creature in [ATTACKER, BLOCKER] {
        ensure!(
            screen.cards_in("table").any(|c| c.name == creature
                && !c.rect.is_empty()
                && screen.window().contains(&c.rect, 1.0)),
            "{creature} is not fully visible at {name}"
        );
    }
    client.screenshot(name)?;
    Ok(())
}

fn centre_x(screen: &Screen, name: &str) -> Option<f32> {
    screen
        .cards_in("table")
        .find(|c| c.name == name)
        .map(|c| c.rect.centre().0)
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e combat_stage"]
fn combat_stage_unicorn_against_wall() {
    e2e::run_with(launch(), |client| {
        to_attack(client)?;
        // Fold the declaration sheet to leave both boards unobstructed.
        client.press("X")?;
        photograph(client, "before-attack")?;
        client.click(card(ATTACKER))?;
        client.wait_until("the Unicorn assigned to the house", |s| {
            !s.at("/interaction/assignments/0/at").is_null()
        })?;
        photograph(client, "attack-preview")?;
        client.press("Space")?;
        let declared = client.wait_until("the declared attacker", |s| {
            priority(s) && !s.at("/view/combat/attackers/0/creature").is_null()
        })?;
        let attacker = declared.at("/view/combat/attackers/0/creature");
        ensure!(declared.at("/view/combat/blockers/0").is_null());
        photograph(client, "attack-declared")?;
        let unblocked = client.screen()?;
        let home = centre_x(&unblocked, BLOCKER).expect("wall on board");
        let flank = centre_x(&unblocked, ATTACKER).expect("unicorn on board");
        ensure!(
            (home - flank).abs() > 55.,
            "attack fixture must be off centre"
        );
        client.press("Space")?;
        let blocked = client.wait_until("the Wall blocking this attacker before damage", |s| {
            priority(s)
                && s.flag("/view/combat/attackers/0/blocked")
                && s.at("/view/combat/blockers/0/attacker") == attacker
                && !s.at("/view/combat/blockers/0/blocker").is_null()
        })?;
        client.wait_until("the Wall glides opposite the attacking Unicorn", |s| {
            centre_x(s, BLOCKER).is_some_and(|x| (x - flank).abs() < 22.)
        })?;
        photograph(client, "block-declared")?;
        let wall = blocked.at("/view/combat/blockers/0/blocker");
        client.timescale(0.025)?;
        client.press("Space")?;
        client.wait_until("two damage marked on the Wall", |s| {
            s.at("/view/battlefield").as_array().is_some_and(|objects| {
                objects
                    .iter()
                    .any(|o| o.get("id") == Some(wall) && o["damage"] == 2)
            })
        })?;
        // Keep the new phase's keyboard focus preview off the battlefield.
        client.pause(true)?;
        client.hover(at(135.0, 130.0))?;
        // The slow clock leaves room for the requests. Pause during each
        // GPU readback so the shot itself cannot advance the strike.
        for (delay, shot) in [
            (1800, "combat-launch"),
            (2000, "combat-approach"),
            (2750, "combat-contact"),
        ] {
            client.pause(false)?;
            std::thread::sleep(Duration::from_millis(delay));
            client.pause(true)?;
            client.screenshot(shot)?;
        }
        client.timescale(1.0)?;
        client.pause(false)?;
        // The visible top of the graveyard is still a "table" card.
        // Use the authoritative battlefield to distinguish the two zones.
        client.wait_until("the Wall still standing after the Unicorn leaves", |s| {
            s.at("/departing") == 0
                && s.at("/view/battlefield").as_array().is_some_and(|objects| {
                    objects.iter().all(|o| o.get("id") != Some(attacker))
                        && objects.iter().any(|o| o.get("id") == Some(wall))
                })
        })?;
        client.hover(at(95.0, 120.0))?;
        client.wait_until("the Wall returns to the centre", |s| {
            centre_x(s, BLOCKER).is_some_and(|x| (x - home).abs() < 5.)
        })?;
        client.screenshot("after-combat")?;
        Ok(())
    });
}
