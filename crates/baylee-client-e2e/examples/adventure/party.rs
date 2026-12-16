//! A second real window signs in independently. Each window must see
//! the other avatar and agree on the roster after both party changes.
use super::{enter, guest, return_to_hub, ui, visit};
use baylee_client_e2e::prelude::*;
use std::path::Path;
use ui::{click, photograph, visible, walk};

const LEADER: &str = "Liora";
const FRIEND: &str = "Enno";

pub(super) fn run(binary: &Path, launch: &Launch, dir: &Path) -> Result<()> {
    // Let both clients finish warming up their renderers before either
    // loads the plaza. Restore full resolution for the in-world captures.
    let warmup = launch
        .clone()
        .viewport(Viewport::DESKTOP_FLOOR)
        .preference("reduce_motion", true.into());
    visit(binary, &warmup, &dir.join("leader"), |host| {
        visit(binary, &warmup, &dir.join("friend"), |friend| {
            guest(host, LEADER)?;
            ui::name_hero(host, LEADER)?;
            click(host, "people", 2)?;
            click(host, "cloak", 1)?;
            let town = enter(host)?;
            ensure!(
                town.at("/adventure/player/appearance/people") == "Elf",
                "expected an elf leader"
            );
            walk(host, -7, 24)?;
            walk(host, -5, 35)?;
            guest(friend, FRIEND)?;
            ui::name_hero(friend, FRIEND)?;
            click(friend, "people", 3)?;
            let town = enter(friend)?;
            ensure!(
                town.at("/adventure/player/appearance/people") == "Dwarf",
                "expected a dwarf friend"
            );
            walk(friend, 13, 26)?;
            walk(friend, 16, 43)?;
            host.resize(launch.opens_at())?;
            friend.resize(launch.opens_at())?;
            converse(host, friend, "chat-zone", "Treffen wir uns am Brunnen?")?;
            photograph(friend, "gebietschat")?;
            invite(host, friend)?;
            click(host, "close", 0)?;
            click(friend, "close", 0)?;
            converse(friend, host, "chat-party", "Ich bin bereit. Zum Waldtor!")?;
            photograph(host, "gruppenchat")?;
            click(host, "party", 0)?;
            click(friend, "party", 0)?;
            leave(host, friend)?;
            return_to_hub(friend)
        })?;
        return_to_hub(host)
    })
}

/// Wait for the other client to render the line. An optimistic local echo
/// cannot prove delivery. The message includes letters used as hotkeys.
fn converse(sender: &Client, reader: &Client, channel: &str, message: &str) -> Result<()> {
    click(reader, channel, 0)?;
    click(sender, channel, 0)?;
    sender.press("Enter")?;
    sender.type_text(message)?;
    sender.press("Enter")?;
    reader.wait_until("chat visible to the other player", |s| {
        ui::legible(s, message)
    })?;
    Ok(())
}

fn invite(host: &mut Client, friend: &mut Client) -> Result<()> {
    host.wait_until("Enno visible on the leader's plaza", |s| s.shows(FRIEND))?;
    friend.wait_until("Liora visible on the friend's plaza", |s| s.shows(LEADER))?;
    photograph(host, "marktplatz")?;
    click(host, "party", 0)?;
    let panel = host.wait_until("one possible invitation", |s| {
        s.shows(FRIEND) && s.shows("Einladen") && visible(s, "close", 0)
    })?;
    // The slot is an index in the current roster, not the order of login.
    // Never invite a stranger if an extra player has joined this stack.
    let invites: Vec<_> = panel
        .at("/ui_nodes")
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| &row["stop"])
        .filter(|stop| stop["table"] == "adventure" && stop["id"] == "invite")
        .filter_map(|stop| u8::try_from(stop["item"].as_u64()?).ok())
        .collect();
    let [item] = invites.as_slice() else {
        bail!("expected only Enno to be available for an invitation in this isolated stack");
    };
    click(host, "nearby-player", *item)?;
    host.wait_until("player actions for Enno", |s| {
        s.shows(FRIEND) && visible(s, "player-friend", 0) && visible(s, "player-invite", 0)
    })?;
    photograph(host, "spieleraktionen")?;
    click(host, "player-friend", 0)?;
    host.wait_until("friend addition confirmed by the realm", |s| {
        s.shows("Aus Freundesliste entfernen")
    })?;
    click(host, "player-invite", 0)?;
    click(host, "party", 0)?;
    friend.wait_until("invitation from Liora", |s| {
        s.shows("Liora lädt dich") && visible(s, "answer", 0)
    })?;
    photograph(friend, "einladung")?;
    click(friend, "answer", 0)?;
    friend.wait_until("accepted invitation", |s| {
        !visible(s, "answer", 0) && visible(s, "party", 0)
    })?;
    click(friend, "party", 0)?;
    for client in [&*host, &*friend] {
        client.wait_until("both names on a two-person roster", |s| {
            visible(s, "leave", 0) && s.shows("2/4") && s.shows(LEADER) && s.shows(FRIEND)
        })?;
    }
    photograph(host, "gruppe")?;
    photograph(friend, "gruppe")
}

fn leave(host: &Client, friend: &Client) -> Result<()> {
    click(friend, "leave", 0)?;
    for client in [host, friend] {
        client.wait_until("solo again after Enno left", |s| {
            !visible(s, "leave", 0) && s.shows("1/4") && s.shows("Einladen")
        })?;
        click(client, "close", 0)?;
    }
    Ok(())
}
