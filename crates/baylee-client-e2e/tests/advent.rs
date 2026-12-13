//! A local puzzle, driven through the same decisions as the player. The
//! reward fixture comes into play only after the real engine reports a win.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::time::Duration;

fn photograph(client: &mut Client, name: &str) -> Result<()> {
    client.hover(at(95.0, 120.0))?;
    client.settled()?;
    client.screenshot(name)?;
    Ok(())
}

fn attack(client: &mut Client, turn: u64) -> Result<()> {
    let screen = client.wait_until("one legal attacker", |s| {
        s.at("/interaction/pending/ChooseAttackers/attackers")
            .as_array()
            .is_some_and(|options| options.len() == 1)
            && s.control("1").is_some()
    })?;
    anyhow::ensure!(screen.at("/view/turn") == turn);
    if turn == 3 {
        screen.locate(&in_hand("Forest"))?;
    }
    // The defender is already selected. Use the visible Attack All control.
    client.click(press("1"))?;
    client.wait_until("the assignment can be submitted", |s| {
        s.control("Confirm").is_some()
    })?;
    if turn == 3 {
        photograph(client, "final-attack")?;
    }
    client.click(press("Confirm"))?;
    Ok(())
}

fn pass_to_decision(client: &Client) -> Result<()> {
    for _ in 0..24 {
        let before = client.wait_until("priority, attack or result", |s| {
            !s.at("/interaction/pending/ChooseAttackers").is_null()
                || !s.at("/interaction/pending/GameOver").is_null()
                || (!s.at("/interaction/pending/Priority").is_null()
                    && s.control("Confirm").is_some())
        })?;
        if before.at("/interaction/pending/Priority").is_null() {
            return Ok(());
        }
        client.click(press("Confirm"))?;
        client.wait_until("the priority stop changed", |s| {
            s.at("/view/seq") != before.at("/view/seq")
                || s.at("/view/step") != before.at("/view/step")
                || s.at("/view/turn") != before.at("/view/turn")
        })?;
    }
    anyhow::bail!("no new decision in 24 priority stops")
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e door_eight"]
fn door_eight_wins_with_the_drawn_forest_still_in_hand() {
    let launch = Launch::new().lang("de").viewport(Viewport::LAPTOP);
    e2e::run_with(launch, |client| {
        for action in ["lobby", "launch"] {
            let reply = client
                .devctl()
                .post("advent", &json!({"action":action,"door":8}))?;
            anyhow::ensure!(reply["ok"] == true, "cannot stage the local calendar");
        }
        client.wait_for("the local table", Duration::from_secs(60), |s| {
            s.at_rest() && s.at("/phase") == "Playing" && s.locate(&in_hand("Giant Growth")).is_ok()
        })?;
        client.click(card("Forest"))?;
        client.wait_until("the Forest is tapped", |s| {
            s.at("/interaction/pending/Priority/legal/mana_abilities")
                .as_array()
                .is_some_and(Vec::is_empty)
        })?;
        client.click(in_hand("Giant Growth"))?;
        client.wait_until("cast", |s| s.control("SendArmed").is_some())?;
        client.click(press("SendArmed"))?;
        client.wait_until("targeting", |s| {
            s.control("0").is_some() && !s.at("/interaction/pending/ChooseTargets").is_null()
        })?;
        client.hover(press("0"))?;
        client.settled()?;
        client.screenshot("hawk-preview")?;
        client.click(press("0"))?;
        client.wait_until("the Hawk is selected", |s| {
            s.at("/interaction/selected") == 1
        })?;
        client.click(press("Confirm"))?;
        client.wait_until("Giant Growth on the stack", |s| {
            s.control("StackRun").is_some()
        })?;
        photograph(client, "spell")?;
        client.click(press("StackRun"))?;
        client.wait_until("spell resolved", |s| s.control("StackRun").is_none())?;
        pass_to_decision(client)?;
        attack(client, 1)?;
        pass_to_decision(client)?;
        attack(client, 3)?;
        pass_to_decision(client)?;
        let end = client.wait_until("victory", |s| s.at("/phase") == "Finished")?;
        anyhow::ensure!(end.at("/interaction/pending/GameOver/winner/Player") == 0);
        end.locate(&in_hand("Forest"))?;
        photograph(client, "victory")?;
        let reply = client.devctl().post(
            "advent",
            &json!({"action":"victory","submission":"unlocked"}),
        )?;
        anyhow::ensure!(reply["ok"] == true, "offline reward unavailable");
        photograph(client, "reward-preview")
    });
}
