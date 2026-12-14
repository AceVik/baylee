//! The payment draft at the real table (`docs/client.md` §"One payment
//! draft"): a spell the lands can pay is armed with its taps lit, a click on
//! a lit land strikes it and another kind pays instead, a click on a dark
//! land chooses it with its colour settled, and the pay row's ✓ casts the
//! spell with the taps the player left in. Nothing reaches the engine before
//! that press.

use std::time::Duration;

use baylee_client_e2e::prelude::*;

/// The player's lands and the house's one creature (a target for Putrefy).
const BOARD: &str = "Forest; Forest; Swamp; City of Brass; 1:Grizzly Bears";

/// The player's whole opening hand.
const HAND: &str = "Sprouting Thrinax; Grizzly Bears; Putrefy";

fn launch() -> Launch {
    Launch::new()
        .lang("de")
        .preference("reduce_motion", true.into())
        .env("BAYLEE_DEV_SEAT_BOARD", BOARD)
        .env("BAYLEE_DEV_SEAT_HAND", HAND)
}

/// Into the player's own main phase, with a spell the lands can pay.
fn to_my_main_phase(client: &Client) -> Result<Screen> {
    client.play_offline()?;
    client.click(press("Play(PlayHouse)"))?;
    client.wait_for("the opening hand", Duration::from_secs(60), |s| {
        s.in_duel() && s.at_rest() && s.cards_in("hand").next().is_some()
    })?;
    client.press("K")?;
    // Two creatures and an instant in hand: two or more within the lands'
    // reach is the player's own main phase with the stack empty, where
    // only the instant would be on the house's turn. A client that stops
    // anywhere else for the instant (the house's turn, the player's own
    // upkeep) is passed on with `Space`.
    for _ in 0..40 {
        let screen = client.wait_for(
            "the player's own main phase, or a stop elsewhere",
            Duration::from_secs(180),
            |s| s.at_rest() && (mine(s) || asked_elsewhere(s)),
        )?;
        if mine(&screen) {
            return Ok(screen);
        }
        let seq = screen.at("/view/seq").as_u64();
        client.press("Space")?;
        client.wait_for("the game moving on", Duration::from_secs(60), |s| {
            s.at("/view/seq").as_u64() != seq
        })?;
    }
    bail!("the player's own main phase never came")
}

/// The player's own main phase, with the creatures within the lands' reach.
fn mine(s: &Screen) -> bool {
    s.at("/view/active") == s.at("/view/seat")
        && s.at("/reachable").as_u64().is_some_and(|n| n >= 2)
}

/// The player is asked anywhere but in their own main phase.
fn asked_elsewhere(s: &Screen) -> bool {
    s.at("/view/awaiting") == s.at("/view/seat")
        && (s.at("/view/active") != s.at("/view/seat") || s.at("/view/step") != "Main")
}

/// Photographs the table with the pointer moved off every card, so no
/// card's preview stands over the lands.
fn photograph(client: &mut Client, name: &str) -> Result<()> {
    client.hover(at(1000.0, 130.0))?;
    client.wait_until("nothing hovered", |s| s.at_rest() && s.hovered().is_none())?;
    client.screenshot(name)?;
    Ok(())
}

/// The object slots a field of `/state.pay` names.
fn slots(screen: &Screen, field: &str) -> Vec<u64> {
    screen
        .at(&format!("/pay/{field}"))
        .as_array()
        .map_or_else(Vec::new, |ids| {
            ids.iter().filter_map(serde_json::Value::as_u64).collect()
        })
}

/// Where the card standing for `slot` is drawn on the table.
fn on_table(screen: &Screen, slot: u64) -> Result<Target> {
    let Some(card) = screen.cards_in("table").find(|c| c.object == slot) else {
        bail!("no card on the table stands for object {slot}");
    };
    let (x, y) = card.rect.centre();
    Ok(at(x, y))
}

/// The name of the card standing for `slot` on the table.
fn name_of(screen: &Screen, slot: u64) -> String {
    screen
        .cards_in("table")
        .find(|c| c.object == slot)
        .map_or_else(String::new, |c| c.name.clone())
}

/// The armed spell's draft, as the player sees it before and after the
/// corrections: photographed for the owner at each step (`target/e2e/…`).
#[test]
#[ignore = "opens a client window: cargo dev e2e payment_draft"]
fn a_payment_draft_is_corrected_on_the_table_and_paid_on_its_row() {
    e2e::run_with(launch(), |client| {
        to_my_main_phase(client)?;
        photograph(client, "main-phase")?;

        // Arm Sprouting Thrinax ({B}{R}{G}): its taps are lit and nothing is
        // sent.
        client.click(in_hand("Sprouting Thrinax"))?;
        let armed = client.wait_until("the Thrinax armed", |s| {
            !s.at("/armed").is_null() && !s.at("/pay").is_null()
        })?;
        let suggested = slots(&armed, "suggested");
        ensure!(
            suggested.len() == 3,
            "three lands pay {{B}}{{R}}{{G}}: {suggested:?}"
        );
        ensure!(slots(&armed, "chosen").is_empty() && slots(&armed, "struck").is_empty());
        ensure!(
            armed.at("/pay/open").as_u64() == Some(0),
            "the draft pays it all"
        );
        armed.expect_shows("Sprouting Thrinax")?;
        client.keep("armed", &armed);
        photograph(client, "armed")?;

        // Strike the lit Forest: no other source makes green, so the other
        // Forest pays instead; the spell stays armed and nothing is sent.
        let forest = *suggested
            .iter()
            .find(|slot| name_of(&armed, **slot) == "Forest")
            .expect("a Forest pays the green");
        client.click(on_table(&armed, forest)?)?;
        let struck = client.wait_until("the Forest struck", |s| {
            slots(s, "struck").contains(&forest)
        })?;
        ensure!(!struck.at("/armed").is_null(), "the spell is still armed");
        ensure!(
            !slots(&struck, "suggested").contains(&forest),
            "the struck Forest is no longer suggested"
        );
        ensure!(struck.at("/pay/open").as_u64() == Some(0), "the twin pays");
        client.keep("struck", &struck);
        photograph(client, "struck")?;

        // Put it back by hand: a dark land chosen, drawn turned.
        client.click(on_table(&struck, forest)?)?;
        let chosen = client.wait_until("the Forest chosen", |s| {
            slots(s, "chosen").contains(&forest)
        })?;
        ensure!(slots(&chosen, "struck").is_empty());
        client.keep("chosen", &chosen);
        photograph(client, "chosen")?;

        // Pay: the spell is cast with the taps the player left in.
        client.press("Space")?;
        let cast = client.wait_for("the Thrinax cast", Duration::from_secs(30), |s| {
            s.at("/armed").is_null()
                && s.at("/pay").is_null()
                && s.cards_in("hand").all(|c| c.name != "Sprouting Thrinax")
        })?;
        client.keep("cast", &cast);
        photograph(client, "cast")?;
        Ok(())
    });
}

/// The same table photographed with a spell armed and nothing else, for a
/// client of any version: the "before" of the owner's comparison.
#[test]
#[ignore = "opens a client window: cargo dev e2e payment_draft"]
fn payment_draft_shot_of_an_armed_spell() {
    e2e::run_with(launch(), |client| {
        to_my_main_phase(client)?;
        client.click(in_hand("Sprouting Thrinax"))?;
        let armed = client.wait_until("the Thrinax armed", |s| !s.at("/armed").is_null())?;
        client.keep("armed", &armed);
        photograph(client, "armed")?;
        Ok(())
    });
}
