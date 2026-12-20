//! Angels against dragons, eight turns in: four attackers, three blocks, and
//! two waves of damage, since True Conviction gives every angel double
//! strike. The second wave fells the Shivan Dragon.
//!
//! The boards lie larger and nearer to each other than the ring lays them, at
//! the free table, and the camera stands close. What is cut out of the window
//! holds both name plates and no lands, which lie just outside it.
//!
//! The take begins with the blocks declared and ends in the damage step, where
//! every card still stands where it stood: a stop holds the game there, and
//! Avacyn keeps the angels from dying, and every dragon blocks, so none moves
//! up when one falls. Only the fallen dragon's place, the
//! life totals and the marks of damage differ between the end and the start.
use super::studio::{FRAME_TALL, Take, camera, film_set, park, scene, stage};
use baylee_client_e2e::prelude::*;
use serde_json::{Value, json};
use std::time::Duration;

const BOARD: &str = "0:True Conviction;0:Akroma, Angel of Wrath;0:Avacyn, Angel of Hope;\
                     0:Serra Angel;0:Giada, Font of Hope;0:Inspiring Overseer;\
                     1:Mountain;1:Castle Embereth;1:Forgotten Cave;1:Smoldering Crater;\
                     1:Shivan Dragon;1:Thunder Dragon;1:Thundermaw Hellkite";
const HAND: &str = "0:Wrath of God;0:Baneslayer Angel;0:Sun Titan";
/// Who attacks, and who the house blocks it with. Akroma has protection from
/// red, so no dragon can stand in her way.
const ATTACK: [(&str, Option<&str>); 4] = [
    ("Akroma, Angel of Wrath", None),
    ("Serra Angel", Some("Shivan Dragon")),
    ("Giada, Font of Hope", Some("Thunder Dragon")),
    ("Inspiring Overseer", Some("Thundermaw Hellkite")),
];

/// A player's rail that stops where this scene has something to show: the
/// main phase, attackers, blockers and damage, on one's own turn.
pub fn rail(launch: Launch) -> Launch {
    const STOPS: [usize; 4] = [3, 5, 6, 7];
    let own: Vec<bool> = (0..12).map(|step| !STOPS.contains(&step)).collect();
    launch
        .preference("defaults_epoch", json!(1))
        .preference("orders", json!({"skip": [own, vec![true; 12]]}))
}

/// A free table (`TableView::free`): each board moved, in hundred-thousandths
/// of the table's width and depth, and sized, in thousandths.
pub fn boards(seats: usize, placed: &[(i32, i32, i32)]) -> Value {
    let placed: serde_json::Map<String, Value> = placed
        .iter()
        .enumerate()
        .map(|(seat, (x, y, scale))| {
            let rank = u8::from(seat == 0);
            let board = json!({"x": x, "y": y, "turn": 0, "scale": scale, "rank": rank});
            (seat.to_string(), board)
        })
        .collect();
    json!({"arrangement": "free", "free": {seats.to_string(): placed}})
}

pub fn priority_in(s: &Screen, step: &str) -> bool {
    s.at_rest()
        && s.at("/view/step") == step
        && !s.at("/interaction/pending/Priority").is_null()
        && s.control("Confirm").is_some()
}

fn named(s: &Screen, id: &Value) -> String {
    s.at("/view/battlefield")
        .as_array()
        .into_iter()
        .flatten()
        .find(|o| o["id"] == *id)
        .and_then(|o| o["name"].as_str())
        .unwrap_or_default()
        .to_owned()
}

/// From the first main phase to the declared blocks, each creature sent at
/// its defender's seat and met by the blocker the scene expects.
pub fn fight(client: &Client, attack: &[(&str, u8, Option<&str>)]) -> Result<()> {
    client.wait_for("the first main phase", Duration::from_secs(60), |s| {
        priority_in(s, "Main")
    })?;
    client.press("Space")?;
    client.wait_until("the attack's question", |s| {
        !s.at("/interaction/pending/ChooseAttackers").is_null()
    })?;
    client.press("X")?;
    for (n, (attacker, seat, _)) in attack.iter().enumerate() {
        // Press the defender's plate, then send the creature.
        let aim = format!("Defender(Player(PlayerId({seat})))");
        let plate = client.screen()?.at(&format!("/plates/{seat}/rect")).clone();
        let side = |n: usize| plate[n].as_f64().unwrap_or_default();
        #[allow(clippy::cast_possible_truncation)] // a place in the window
        let middle = (
            (side(0) + side(2) / 2.0) as f32,
            (side(1) + side(3) / 2.0) as f32,
        );
        client.click(at(middle.0, middle.1))?;
        client.wait_until("the aim at the defender", |s| {
            s.at("/interaction/focus") == aim.as_str()
        })?;
        client.click(card(*attacker))?;
        client.wait_until("the attacker on its way", |s| {
            s.at("/interaction/assignments")
                .as_array()
                .is_some_and(|all| {
                    all.len() == n + 1 && all.iter().any(|a| a["at"] == aim.as_str())
                })
        })?;
    }
    client.press("Space")?;
    client.wait_until("the attack", |s| priority_in(s, "DeclareAttackers"))?;
    client.press("Space")?;
    let blocked = client.wait_for("the blocks", Duration::from_secs(90), |s| {
        priority_in(s, "DeclareBlockers")
    })?;
    for (attacker, seat, blocker) in attack {
        ensure!(
            blocked
                .at("/view/combat/attackers")
                .as_array()
                .into_iter()
                .flatten()
                .any(|a| named(&blocked, &a["creature"]) == *attacker
                    && a["defending"]["Player"] == *seat),
            "{attacker} does not fly at seat {seat}"
        );
        let by = blocked
            .at("/view/combat/blockers")
            .as_array()
            .into_iter()
            .flatten()
            .find(|b| named(&blocked, &b["attacker"]) == *attacker)
            .map(|b| named(&blocked, &b["blocker"]));
        ensure!(
            by.as_deref() == *blocker,
            "{attacker} is blocked by {by:?}, not {blocker:?}: the seed plays another game"
        );
    }
    park(client)?;
    // The blockers glide opposite their attackers.
    std::thread::sleep(Duration::from_secs(2));
    Ok(())
}

/// The damage held on the table: both waves went by and the stop stands.
pub fn struck(client: &Client) -> Result<()> {
    let after = client.screen()?;
    ensure!(
        after.at("/view/step") == "CombatDamage",
        "the take left the damage step: {}",
        after.at("/view/step")
    );
    Ok(())
}

#[test]
#[ignore = "films a scene for the website: BAYLEE_SITE_FILM"]
fn combat() {
    let set = |launch: Launch| {
        FRAME_TALL
            .of(rail(launch))
            .env("BAYLEE_DEV_DECKS", "ring-lyra;ring-ryusei")
            .env("BAYLEE_DEV_SEAT_BOARD", BOARD)
            .env("BAYLEE_DEV_SEAT_HAND", HAND)
            .env("BAYLEE_DEV_SEAT_LIFE", "0:14;1:27")
            .setting(
                "table",
                boards(2, &[(12_000, -1500, 1200), (-12_000, 1500, 1200)]),
            )
    };
    scene("combat", set, |client, studio| {
        client.play_the_house()?;
        film_set(client, &json!({"turns": 7, "names": ["", "Joren"]}))?;
        let wear = json!([
            {"seat": 0, "playmat": "moonlit-falls"},
            {"seat": 1, "playmat": "dawn-terrace"},
        ]);
        stage(
            client,
            "advent",
            &json!({"action": "example_table", "wear": wear}),
        )?;
        client.press("K")?;
        let attack = ATTACK.map(|(attacker, blocker)| (attacker, 1, blocker));
        fight(client, &attack)?;
        camera(client, 34.0, (0.0, 0.0))?;
        let take = Take {
            seconds: 5.9,
            fps: 30,
            slower: 5,
        };
        studio.roll(client, take, |client, cue| {
            cue(1.2);
            client.press("Space")?;
            cue(2.7);
            client.press("Space")
        })?;
        struck(client)
    });
}
