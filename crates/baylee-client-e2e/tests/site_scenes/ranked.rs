//! Two ranked players line up before their game: league, division and record
//! of each player and of each deck, the emblems and the circle between them.
//!
//! The harness stages the line-up (`/seed {"arrival_preview":"ranked_1v1"}`)
//! with ratings nobody holds, under invented names. It shows no card, so the
//! loop may dissolve into itself.
use super::studio::{Take, pointer_away, scene, stage};
use baylee_client_e2e::prelude::*;
use serde_json::json;

#[test]
#[ignore = "films a scene for the website: BAYLEE_SITE_FILM"]
fn ranked() {
    let set = |launch: Launch| {
        launch
            .text_step(TextStep::Xl)
            .env("BAYLEE_DEV_DECKS", "duel-skies;duel-stompy")
    };
    scene("ranked", set, |client, studio| {
        client.play_offline()?;
        pointer_away(client, (640.0, 735.0))?;
        let lineup = json!({
            "arrival_preview": "ranked_1v1",
            "arrival_names": ["Elara", "Joren"],
        });
        stage(client, "seed", &lineup)?;
        client.wait_until("both players", |s| s.shows("Elara") && s.shows("Joren"))?;
        std::thread::sleep(std::time::Duration::from_secs(4));
        let take = Take {
            seconds: 7.0,
            fps: 30,
            slower: 3,
        };
        studio.roll(client, take, |_, _| Ok(()))
    });
}
