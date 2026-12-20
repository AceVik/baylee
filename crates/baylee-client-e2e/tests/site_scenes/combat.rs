//! Angels against dragons: four attackers, three blocks, and the damage.
//!
//! The take begins with the blocks declared and ends in the damage step, where
//! every card still stands where it stood: a stop holds the game there, and
//! Avacyn keeps the angels from dying. So the loop's end dissolves into its
//! beginning without a card between two places.
use super::studio::{Take, camera, park, scene, stage};
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::time::Duration;

const BOARD: &str = "0:Akroma, Angel of Wrath;0:Avacyn, Angel of Hope;0:Serra Angel;\
                     0:Giada, Font of Hope;0:Inspiring Overseer;\
                     1:Mountain;1:Castle Embereth;1:Forgotten Cave;1:Smoldering Crater;\
                     1:Volcanic Dragon;1:Shivan Dragon;1:Two-Headed Dragon;\
                     1:Thundermaw Hellkite;1:Shivan Hellkite";
const HAND: &str = "0:Wrath of God;0:Baneslayer Angel;0:Sun Titan;0:Lightning Greaves;0:Plains";
/// Who attacks, and who the house blocks it with. Akroma has protection from
/// red, so no dragon can stand in her way.
const ATTACK: [(&str, Option<&str>); 4] = [
    ("Akroma, Angel of Wrath", None),
    ("Serra Angel", Some("Shivan Dragon")),
    ("Giada, Font of Hope", Some("Thundermaw Hellkite")),
    ("Inspiring Overseer", Some("Shivan Hellkite")),
];

/// A player's rail that stops where this scene has something to show: the
/// main phase, attackers, blockers and damage, on one's own turn.
fn rail() -> serde_json::Value {
    const STOPS: [usize; 4] = [3, 5, 6, 7];
    let own: Vec<bool> = (0..12).map(|step| !STOPS.contains(&step)).collect();
    json!({"skip": [own, vec![true; 12]]})
}

pub fn priority_in(s: &Screen, step: &str) -> bool {
    s.at_rest()
        && s.at("/view/step") == step
        && !s.at("/interaction/pending/Priority").is_null()
        && s.control("Confirm").is_some()
}

fn named(s: &Screen, id: &serde_json::Value) -> String {
    s.at("/view/battlefield")
        .as_array()
        .into_iter()
        .flatten()
        .find(|o| o["id"] == *id)
        .and_then(|o| o["name"].as_str())
        .unwrap_or_default()
        .to_owned()
}

#[test]
#[ignore = "films a scene for the website: BAYLEE_SITE_FILM"]
fn combat() {
    let set = |launch: Launch| {
        launch
            .preference("defaults_epoch", json!(1))
            .preference("orders", rail())
            .env("BAYLEE_DEV_DECKS", "ring-lyra;ring-ryusei")
            .env("BAYLEE_DEV_SEAT_BOARD", BOARD)
            .env("BAYLEE_DEV_SEAT_HAND", HAND)
    };
    scene("combat", set, |client, studio| {
        client.play_the_house()?;
        stage(client, "seed", &json!({"seat_names": ["", "Rowan"]}))?;
        let wear = json!([{"seat": 0, "playmat": "moonlit-falls"}, {"seat": 1, "playmat": "dawn-terrace"}]);
        stage(
            client,
            "advent",
            &json!({"action": "example_table", "wear": wear}),
        )?;
        client.press("K")?;
        client.wait_until("the first main phase", |s| priority_in(s, "Main"))?;
        client.press("Space")?;
        client.wait_until("the attack's question", |s| {
            !s.at("/interaction/pending/ChooseAttackers").is_null()
        })?;
        client.press("X")?;
        for (attacker, _) in ATTACK {
            client.click(card(attacker))?;
        }
        client.press("Space")?;
        client.wait_until("the attack", |s| priority_in(s, "DeclareAttackers"))?;
        client.press("Space")?;
        let blocked = client.wait_for("the blocks", Duration::from_secs(60), |s| {
            priority_in(s, "DeclareBlockers")
        })?;
        for (attacker, blocker) in ATTACK {
            let by = blocked
                .at("/view/combat/blockers")
                .as_array()
                .into_iter()
                .flatten()
                .find(|b| named(&blocked, &b["attacker"]) == attacker)
                .map(|b| named(&blocked, &b["blocker"]));
            ensure!(
                by.as_deref() == blocker,
                "{attacker} is blocked by {by:?}, not {blocker:?}: the seed plays another game"
            );
        }
        camera(client, 105.0, (0.0, -20.0))?;
        // The blockers glide opposite their attackers.
        std::thread::sleep(Duration::from_secs(2));
        park(client)?;
        let take = Take {
            seconds: 5.9,
            fps: 30,
            slower: 5,
        };
        studio.roll(client, take, |client, cue| {
            // Akroma strikes first and unblocked, then the others trade.
            cue(1.4);
            client.press("Space")?;
            cue(2.9);
            client.press("Space")
        })?;
        let after = client.screen()?;
        ensure!(
            after.at("/view/step") == "CombatDamage",
            "the take left the damage step: {}",
            after.at("/view/step")
        );
        Ok(())
    });
}
