//! The deck builder at work: a search narrows as it is typed, a card goes
//! into the deck, the curve and the colours answer, and it comes out again.
//!
//! The pool draws the registry's printings, and a search for nothing begins
//! with crossover cards. So the scene opens on a search, every letter it
//! types narrows that search, and what the search shows is checked like
//! every other card (`cargo tools site pictures`).
use super::studio::{Studio, Take, pointer_away, scene};
use baylee_client_e2e::prelude::*;
use std::time::Duration;

/// As low as the pool shows two whole rows and nothing of a third.
const WIDE: Viewport = Viewport::new("site-wide", 1424, 834);
const SEARCH: &str = "serra";
const MORE: &str = " angel";
const CARD: &str = "Serra Angel";

/// The pool's "+" beneath the tile that carries this name.
fn add_to_deck(screen: &Screen, name: &str) -> Result<Target> {
    let tile = screen
        .nodes()
        .iter()
        .filter(|n| n.text.as_deref() == Some(name) && n.rect.x < 800.0)
        .map(|n| n.rect)
        .next()
        .ok_or_else(|| anyhow::anyhow!("{name} is not in the pool's picture"))?;
    let (x, y) = tile.centre();
    let distance = |c: &baylee_client_e2e::screen::Control| {
        let (cx, cy) = c.rect.centre();
        (cx - x).powi(2) + (cy - y).powi(2)
    };
    screen
        .controls()
        .iter()
        .filter(|c| c.press.starts_with("Build(AddFromPool(") && c.rect.y > tile.y)
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .map(|c| press(c.press.clone()))
        .ok_or_else(|| anyhow::anyhow!("no way to add {name}"))
}

/// The deck row's "−" beside this name.
fn take_out(screen: &Screen, name: &str) -> Result<Target> {
    let row = screen
        .nodes()
        .iter()
        .filter(|n| n.text.as_deref() == Some(name) && n.rect.x > 850.0)
        .map(|n| n.rect)
        .next()
        .ok_or_else(|| anyhow::anyhow!("{name} is not on the deck's list"))?;
    let y = row.centre().1;
    screen
        .controls()
        .iter()
        .find(|c| c.press.starts_with("Build(RemoveRow(") && (c.rect.centre().1 - y).abs() < 14.0)
        .map(|c| press(c.press.clone()))
        .ok_or_else(|| anyhow::anyhow!("no way to take {name} out"))
}

fn open(client: &Client) -> Result<()> {
    client.play_offline()?;
    client.click(press("Header(Nav(1))"))?;
    client.click(press("Decks(Edit(0))"))?;
    client.settled()?;
    client.click(press("Build(SetPoolView(Grid))"))?;
    // Cards the deck holds stay in the pool's picture.
    client.click(press("Build(ToggleHideInDeck)"))?;
    client.click(press("Build(FocusBuild(Search))"))?;
    client.type_text(SEARCH)?;
    client.click(press("Build(SetTab(Stats))"))?;
    client.settled()?;
    to_the_curve(client)?;
    client.click(press("Build(FocusBuild(Search))"))?;
    pointer_away(client, AWAY)?;
    client.settled()?;
    Ok(())
}

/// Down from the figures to the curve and the colours under it.
fn to_the_curve(client: &Client) -> Result<()> {
    client.scroll(at(1130.0, 480.0), 19.0)
}

/// The deck's list from its first row: the two tabs share one place.
fn to_the_top(client: &Client) -> Result<()> {
    client.scroll(at(1130.0, 480.0), -80.0)
}

/// Under the two panels.
const AWAY: (f32, f32) = (840.0, 822.0);

/// Types the search out, adds the card, shows the list, takes the card out
/// again and ends where it began.
fn perform(client: &Client, cue: &dyn Fn(f32)) -> Result<()> {
    for (letter, second) in MORE.chars().zip(0_u8..) {
        cue(0.12_f32.mul_add(f32::from(second), 0.7));
        client.type_text(&letter.to_string())?;
    }
    cue(2.3);
    let screen = client.screen()?;
    client.click(add_to_deck(&screen, CARD)?)?;
    pointer_away(client, AWAY)?;
    cue(4.0);
    client.click(press("Build(SetTab(Main))"))?;
    to_the_top(client)?;
    pointer_away(client, AWAY)?;
    cue(5.1);
    let screen = client.screen()?;
    client.click(take_out(&screen, CARD)?)?;
    pointer_away(client, AWAY)?;
    cue(6.0);
    client.click(press("Build(SetTab(Stats))"))?;
    to_the_curve(client)?;
    client.click(press("Build(FocusBuild(Search))"))?;
    pointer_away(client, AWAY)?;
    for step in 0..MORE.len() {
        #[allow(clippy::cast_precision_loss)]
        cue(0.07_f32.mul_add(step as f32, 6.7));
        client.press("Backspace")?;
    }
    Ok(())
}

#[test]
#[ignore = "films a scene for the website: BAYLEE_SITE_FILM"]
fn deck_builder() {
    let set = |launch: Launch| {
        launch
            .viewport(WIDE)
            .env("BAYLEE_DEV_SCALE", "1.35")
            .env("BAYLEE_DEV_DECKS", "duel-skies;duel-stompy")
    };
    scene("deck-builder", set, |client, studio| {
        open(client)?;
        // The builder opened on a pool nobody had searched yet.
        studio.start_over(client)?;
        // Once for the pictures: every result on the way is then at hand,
        // and no frame shows a tile still empty.
        perform(client, &|_| std::thread::sleep(Duration::from_millis(600)))?;
        client.settled()?;
        let take = Take {
            seconds: 8.0,
            fps: 30,
            slower: 3,
        };
        studio.roll(client, take, |client, cue| perform(client, cue))
    });
}
