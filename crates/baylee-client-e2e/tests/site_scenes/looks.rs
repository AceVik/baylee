//! Choosing a sleeve and a playmat for a deck, and the table that wears them.
//!
//! Two takes, joined by `cargo tools site join`: the deck's appearance page,
//! then a game about to begin. Neither shows a card, only backs, so the two
//! may dissolve into each other. The designs are the example ones
//! (`data/looks/examples`), which is what the picture's caption says.
use super::combat::boards;
use super::studio::{FRAME_TALL, Frame, Take, camera, film_set, pointer_away, scene, stage};
use baylee_client_e2e::prelude::*;
use serde_json::json;

/// Tall enough that the appearance page stands clear of the version badge.
const GALLERY: Frame = Frame {
    viewport: Viewport::new("site-gallery", 1280, 790),
    scale: "1.5",
};
/// Under the page, where nothing lights up.
const AWAY: (f32, f32) = (640.0, 775.0);
const SLEEVE: &str = "night-watch";
const PLAYMAT: &str = "sun-garden";

#[test]
#[ignore = "films a scene for the website: BAYLEE_SITE_FILM"]
fn looks_gallery() {
    let set = |launch: Launch| {
        GALLERY
            .of(launch)
            .env("BAYLEE_DEV_DECKS", "duel-skies;duel-stompy")
    };
    scene("looks-gallery", set, |client, studio| {
        client.play_offline()?;
        let page = json!({
            "action": "example_gallery",
            "deck": "Azorius Skies",
            "sleeve": "crystal-peak",
            "playmat": "twilight-arena",
        });
        stage(client, "advent", &page)?;
        client.wait_until("the appearance page", |s| s.shows("Deck appearance"))?;
        pointer_away(client, AWAY)?;
        client.settled()?;
        let take = Take {
            seconds: 5.7,
            fps: 30,
            slower: 3,
        };
        studio.roll(client, take, |client, cue| {
            let choose = |second: f32, what: &str| {
                cue(second);
                client.click(text(what))?;
                pointer_away(client, AWAY)
            };
            choose(0.8, "Night Watch")?;
            choose(1.9, "Apply to this deck")?;
            choose(2.9, "Playmat")?;
            choose(3.8, "Sun Garden")?;
            choose(4.9, "Apply to this deck")
        })
    });
}

#[test]
#[ignore = "films a scene for the website: BAYLEE_SITE_FILM"]
fn looks_table() {
    let set = |launch: Launch| {
        FRAME_TALL
            .of(launch)
            .env("BAYLEE_DEV_DECKS", "duel-skies;duel-stompy")
            .env("BAYLEE_DEV_SEAT_LIFE", "0:20;1:20")
            .setting(
                "table",
                boards(2, &[(-9000, 2500, 1150), (9000, -2500, 1150)]),
            )
    };
    scene("looks-table", set, |client, studio| {
        client.play_the_house()?;
        film_set(client, &json!({"names": ["", "Joren"]}))?;
        let wear = json!([
            {"seat": 0, "sleeve": SLEEVE, "playmat": PLAYMAT},
            {"seat": 1, "sleeve": "tidal-palace", "playmat": "star-observatory"},
        ]);
        stage(
            client,
            "advent",
            &json!({"action": "example_table", "wear": wear}),
        )?;
        client.press("K")?;
        client.wait_until("the first turn", |s| {
            s.at_rest() && s.control("Keep").is_none() && s.control("Confirm").is_some()
        })?;
        camera(client, 72.0, (-250.0, -170.0))?;
        let take = Take {
            seconds: 3.0,
            fps: 30,
            slower: 3,
        };
        studio.roll(client, take, |_, _| Ok(()))
    });
}
