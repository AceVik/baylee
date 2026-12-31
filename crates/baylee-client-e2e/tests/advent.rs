//! A local puzzle, driven through the same decisions as the player. The
//! reward fixture comes into play only after the real engine reports a win.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::time::Duration;

#[derive(Clone, Copy)]
enum Input {
    Mouse,
    Finger,
}

impl Input {
    fn choose(self, client: &Client, target: Target) -> Result<()> {
        match self {
            Self::Mouse => client.click(target),
            Self::Finger => client.tap(target),
        }
    }

    fn open_target_list(self, client: &Client) -> Result<()> {
        for action in ["lobby", "launch"] {
            let reply = client
                .devctl()
                .post("advent", &json!({"action":action,"door":8}))?;
            ensure!(reply["ok"] == true, "cannot stage the local calendar");
        }
        client.wait_for("the local table", Duration::from_secs(60), |s| {
            s.at_rest() && s.at("/phase") == "Playing" && s.locate(&in_hand("Giant Growth")).is_ok()
        })?;
        self.choose(client, card("Forest"))?;
        client.wait_until("the Forest is tapped", |s| {
            s.at("/interaction/pending/Priority/legal/mana_abilities")
                .as_array()
                .is_some_and(Vec::is_empty)
        })?;
        if matches!(self, Self::Finger) {
            client.open_phone_hand("Giant Growth")?;
        }
        self.choose(client, in_hand("Giant Growth"))?;
        client.wait_until("cast", |s| s.control("SendArmed").is_some())?;
        self.choose(client, press("SendArmed"))?;
        if matches!(self, Self::Finger) {
            client.open_phone_answers()?;
        }
        client.wait_until("targeting", |s| {
            s.control("0").is_some() && !s.at("/interaction/pending/ChooseTargets").is_null()
        })?;
        Ok(())
    }
}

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

fn pass_to_decision(client: &Client, input: Input) -> Result<()> {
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
        input.choose(client, press("Confirm"))?;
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
        Input::Mouse.open_target_list(client)?;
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
        pass_to_decision(client, Input::Mouse)?;
        attack(client, 1)?;
        pass_to_decision(client, Input::Mouse)?;
        attack(client, 3)?;
        pass_to_decision(client, Input::Mouse)?;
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

fn touch_rect(screen: &Screen, action: &str) -> Result<Rect> {
    let rect = screen.locate(&press(action))?;
    let buttons: Vec<_> = screen.controls().iter().map(|c| c.rect).collect();
    let reach = screen
        .at("/buttons")
        .as_array()
        .and_then(|all| all.iter().find(|b| b["label"] == action))
        .and_then(|b| serde_json::from_value::<f32>(b["reach"].clone()).ok())
        .unwrap_or(44.);
    let (width, height) = rect.touched_with(&buttons, screen.window(), reach);
    ensure!(
        width >= 44.
            && height >= 44.
            && rect.x >= 0.
            && rect.right() <= 844.
            && rect.y >= 0.
            && rect.bottom() <= 390.,
        "unreachable {action} control: {rect:?}, reach {width} x {height}"
    );
    Ok(rect)
}

/// The same Hawk is a legal target and, a moment later, the only attacker.
/// Check the visible tile rather than hitting the creature behind the sheet.
fn inspect_hawk(client: &mut Client, action: &str, name: &str) -> Result<u64> {
    let (before, _) = client.reach(&press(action))?;
    let hawk = before
        .cards_in("table")
        .find(|card| card.name == "Healer's Hawk")
        .ok_or_else(|| anyhow::anyhow!("the Hawk is not on the table"))?
        .object;
    let rect = touch_rect(&before, action)?;
    let (x, y) = rect.centre();
    client.screenshot(name)?;
    client.touch_start(1, x, y)?;
    client.wait_until("the held choice opens its own card", |s| {
        s.hovered() == Some(hawk)
    })?;
    std::thread::sleep(Duration::from_millis(250));
    client.screenshot(&format!("{name}-preview"))?;
    client.touch_end(1, x, y)?;
    let after = client.settled()?;
    for path in [
        "/interaction/pending",
        "/interaction/selected",
        "/interaction/assignments",
    ] {
        ensure!(
            after.at(path) == before.at(path),
            "holding {name} changed {path}"
        );
    }
    Ok(hawk)
}

#[test]
#[ignore = "opens a local puzzle on a touch-sized client"]
fn touch_combat_preview_never_selects_the_target_or_attacker() {
    let launch = Launch::new().lang("de").viewport(Viewport::PHONE);
    e2e::run_with(launch, |client| {
        client.devctl().post("shell", &json!({"input":"touch"}))?;
        Input::Finger.open_target_list(client)?;
        touch_rect(&client.settled()?, "CancelCast")?;
        let target = inspect_hawk(client, "0", "target")?;
        client.tap(press("0"))?;
        client.wait_until("a short tap picks one target", |s| {
            s.at("/interaction/selected") == 1
        })?;
        let (x, y) = touch_rect(&client.settled()?, "Confirm")?.centre();
        client.tap(at(x, y - 21.))?;
        client.wait_until("Giant Growth on the stack", |s| {
            s.at("/view/stack/0/name") == "Giant Growth" && s.control("Confirm").is_some()
        })?;
        pass_to_decision(client, Input::Finger)?;
        ensure!(
            client
                .screen()?
                .at("/view/stack")
                .as_array()
                .is_some_and(Vec::is_empty)
        );
        client.open_phone_answers()?;
        // Defender, attack all and withdraw all precede this one attacker.
        client.wait_until("attack list", |s| {
            s.control("3").is_some() && !s.at("/interaction/pending/ChooseAttackers").is_null()
        })?;
        ensure!(inspect_hawk(client, "3", "attack")? == target);
        client.tap(press("3"))?;
        client.wait_until("a short tap declares the Hawk", |s| {
            s.at("/interaction/assignments/0/creature") == target
        })?;
        let (assigned, _) = client.reach(&press("3"))?;
        let card = touch_rect(&assigned, "3")?;
        let confirm = touch_rect(&assigned, "Confirm")?;
        let skip = touch_rect(&assigned, "DeclareNothing")?;
        ensure!(
            card.bottom() <= confirm.y && skip.right() < confirm.x,
            "overlapping attack answers"
        );
        client.screenshot("assigned")?;
        client.tap(at(confirm.centre().0, confirm.bottom() - 43.))?;
        client.wait_until("the attack was sent", |s| {
            s.at("/interaction/pending/ChooseAttackers").is_null()
        })?;
        client.screenshot("attack-sent")?;
        Ok(())
    });
}
