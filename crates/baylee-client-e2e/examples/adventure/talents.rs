//! A short visual check from the starting plaza. The planner is available
//! at level one and never spends a point on the server.
use super::{enter, guest, return_to_hub, ui};
use baylee_client_e2e::prelude::*;
use ui::{click, legible, photograph, visible};

const FORESIGHT: u8 = 0;
const SECOND_CHANCE: u8 = 1;
const ARCHMAGE: u8 = 33;
const IMMORTAL: u8 = 41;
const MASTERIES: [u8; 6] = [ARCHMAGE, IMMORTAL, 49, 57, 65, 73];

pub(super) fn run(client: &mut Client) -> Result<()> {
    guest(client, "Eira")?;
    ui::name_hero(client, &format!("Eira{}", std::process::id()))?;
    let start = enter(client)?;
    client.press("M")?;
    client.wait_until("town atlas with both roads", |s| {
        visible(s, "atlas-trip", 0) && visible(s, "atlas-trip", 1)
    })?;
    photograph(client, "weltkarte")?;
    client.press("M")?;
    client.wait_until("atlas closed", |s| !visible(s, "atlas-trip", 0))?;

    client.press("C")?;
    click(client, "growth-plan", 0)?;
    client.wait_until("local build preview", |s| legible(s, "Build-Vorschau"))?;
    for mastery in [ARCHMAGE, IMMORTAL] {
        click(client, "growth-node", mastery)?;
        click(client, "growth-plan-path", mastery)?;
        client.wait_until("mastery planned", |s| {
            !visible(s, "growth-plan-path", mastery)
        })?;
    }
    click(client, "growth-node", SECOND_CHANCE)?;
    click(client, "growth-focus", SECOND_CHANCE)?;
    client.wait_until("active talent and all six branches in view", |s| {
        legible(s, "Ablegen") && MASTERIES.iter().all(|&id| visible(s, "growth-node", id))
    })?;
    photograph(client, "talentbaum")?;

    // Hover a different node so the inspector cannot satisfy the tooltip check.
    let tree = client.wait_until("first rank of Foresight", |s| {
        visible(s, "growth-node", FORESIGHT)
    })?;
    let (x, y) = ui::matches(&tree, "growth-node", FORESIGHT)[0].centre();
    client.hover(at(x, y))?;
    client.wait_until("Foresight hover card", |s| {
        legible(s, "Weitsicht") && legible(s, "Rang 1/3")
    })?;
    client.settled()?;
    ui::capture(client, "talentdetails")?;

    click(client, "growth-build", 0)?;
    click(client, "growth-filter", 2)?;
    client.wait_until("learned talents with active Second Chance", |s| {
        visible(s, "growth-jump", SECOND_CHANCE)
            && legible(s, "Zweite Chance")
            && legible(s, " · Aktiv")
            && !legible(s, "Rang 1/3")
    })?;
    photograph(client, "talentfilter")?;
    click(client, "growth-plan", 0)?;
    client.wait_until("preview discarded", |s| legible(s, "Build planen"))?;
    click(client, "close", 0)?;
    ensure!(
        client.settled()?.at("/adventure/player") == start.at("/adventure/player"),
        "the plan or atlas changed the starting hero"
    );
    return_to_hub(client)
}
