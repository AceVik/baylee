//! A second real window signs in independently. Each window must see
//! the other avatar and agree on the roster after both party changes.
use super::{enter, guest, return_to_hub, ui, visit};
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use std::path::Path;
use ui::{click, photograph, visible, walk};

const LEADER: &str = "Liora";
const FRIEND: &str = "Enno";

pub(super) fn run(binary: &Path, launch: &Launch, dir: &Path, seal: bool) -> Result<()> {
    let suffix = if seal {
        std::process::id().to_string()
    } else {
        String::new()
    };
    let leader = format!("{LEADER}{suffix}");
    let ally = format!("{FRIEND}{suffix}");
    // Let both clients finish warming up their renderers before either
    // loads the plaza. Restore full resolution for the in-world captures.
    let warmup = launch
        .clone()
        .viewport(Viewport::DESKTOP_FLOOR)
        .preference("reduce_motion", true.into());
    visit(binary, &warmup, &dir.join("leader"), |host| {
        visit(binary, &warmup, &dir.join("friend"), |friend| {
            guest(host, LEADER)?;
            ui::name_hero(host, &leader)?;
            click(host, "people", 2)?;
            let town = enter(host)?;
            ensure!(
                town.at("/adventure/player/appearance/people") == "Elf",
                "expected an elf leader"
            );
            walk(host, -7, 24)?;
            walk(host, -5, 35)?;
            guest(friend, FRIEND)?;
            ui::name_hero(friend, &ally)?;
            click(friend, "people", 3)?;
            let town = enter(friend)?;
            ensure!(
                town.at("/adventure/player/appearance/people") == "Dwarf",
                "expected a dwarf friend"
            );
            // Stand south of the host, clear of the plaza waypoint.
            walk(friend, 0, 59)?;
            host.resize(launch.opens_at())?;
            friend.resize(launch.opens_at())?;
            converse(host, friend, "chat-zone", "Treffen wir uns am Brunnen?")?;
            arrange_chat(friend)?;
            photograph(friend, "gebietschat")?;
            invite(host, friend, &leader, &ally)?;
            click(host, "close", 0)?;
            click(friend, "close", 0)?;
            converse(friend, host, "chat-party", "Ich bin bereit. Zum Waldtor!")?;
            photograph(host, "gruppenchat")?;
            links(friend, host)?;
            gift(host, friend)?;
            if seal {
                return duel_seal(host, friend);
            }
            click(host, "party", 0)?;
            click(friend, "party", 0)?;
            leave(host, friend)?;
            return_to_hub(friend)
        })?;
        if seal { Ok(()) } else { return_to_hub(host) }
    })
}

/// Check both independent realm views before and after consent.
fn gift(host: &mut Client, friend: &mut Client) -> Result<()> {
    let purse = |s: &Screen| s.at("/adventure/player/gold").as_u64();
    let before = host.wait_until("party member", |s| visible(s, "party-frame", 1))?;
    let sender = purse(&before).context("sender balance")?;
    let recipient = purse(&friend.wait_until("recipient balance", |s| purse(s).is_some())?)
        .context("recipient balance")?;
    let (x, y) = ui::matches(&before, "party-frame", 1)[0].centre();
    host.right_click(at(x, y))?;
    click(host, "trade", 0)?;
    click(host, "trade-gold", 0)?;
    host.wait_until("gold editor", |s| visible(s, "trade-clear", 0))?;
    host.type_text("2")?;
    click(host, "trade-done", 0)?;
    click(host, "trade-review", 0)?;
    host.wait_until("exact payment", |s| {
        ui::legible(s, "2 Gold") && purse(s) == Some(sender)
    })?;
    photograph(host, "goldangebot")?;
    click(host, "barter", 0)?;
    friend.wait_until("gift awaiting consent", |s| {
        visible(s, "confirm", 0) && ui::legible(s, "2 Gold") && purse(s) == Some(recipient)
    })?;
    photograph(friend, "goldgeschenk")?;
    click(friend, "confirm", 0)?;
    host.wait_until("gold debited", |s| purse(s) == sender.checked_sub(2))?;
    friend.wait_until("gold received", |s| purse(s) == Some(recipient + 2))?;
    Ok(())
}

/// Inspect the other client's rendered links, not a local draft.
fn links(sender: &Client, reader: &mut Client) -> Result<()> {
    let message = "[Tauring] + [Forest]";
    sender.press("Enter")?;
    sender.type_text(message)?;
    click(sender, "chat-send", 0)?;
    let screen = reader.wait_until("linked party message", |s| ui::legible(s, message))?;
    let line = screen
        .nodes()
        .iter()
        .find(|n| !n.hidden && n.text.as_deref() == Some(message))
        .context("missing linked text")?;
    reader.hover(at(line.rect.x + 14., line.rect.centre().1))?;
    reader.wait_until("ring details from chat", |s| {
        ui::legible(s, "Maximale LeP +1")
    })?;
    ui::capture(reader, "gegenstandslink")?;
    let screen = reader.wait_until("card span", |s| s.at("/chat/links/cards/0/x").is_number())?;
    let coord = |path| serde_json::from_value::<f32>(screen.at(path).clone());
    reader.hover(at(
        coord("/chat/links/cards/0/x")?,
        coord("/chat/links/cards/0/y")?,
    ))?;
    reader.wait_until("card preview from chat", |s| {
        s.at("/chat/links/previews").as_u64().unwrap_or_default() > 0
    })?;
    reader.settled()?;
    ui::capture(reader, "kartenlink")?;
    reader.hover(at(4., 4.))
}

/// The grips sit immediately outside the channel and collapse controls.
fn arrange_chat(client: &Client) -> Result<()> {
    let before = client.wait_until("chat grips", |s| visible(s, "chat-zone", 0))?;
    let zone = ui::matches(&before, "chat-zone", 0)[0];
    let from = at(zone.x - 10., zone.centre().1);
    client.drag(from, at(zone.x + 35., zone.centre().1 - 26.))?;
    let moved = client.wait_until("move chat", |s| {
        ui::matches(s, "chat-zone", 0)
            .first()
            .is_some_and(|r| r.x > zone.x + 15. && r.y < zone.y - 8.)
    })?;
    let fold = ui::matches(&moved, "chat-minimize", 0)[0];
    let x = fold.x + fold.w + 10.;
    let y = fold.centre().1;
    client.drag(at(x, y), at(x + 86., y - 43.))?;
    client.wait_until("resize chat", |s| {
        ui::matches(s, "chat-minimize", 0)
            .first()
            .is_some_and(|r| r.x > fold.x + 25. && r.y < fold.y - 10.)
    })?;
    Ok(())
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

fn invite(host: &mut Client, friend: &mut Client, leader: &str, ally: &str) -> Result<()> {
    host.wait_until("Enno visible on the leader's plaza", |s| s.shows(ally))?;
    friend.wait_until("Liora visible on the friend's plaza", |s| s.shows(leader))?;
    photograph(host, "marktplatz")?;
    click(host, "party", 0)?;
    let panel = host.wait_until("one possible invitation", |s| {
        s.shows(ally) && s.shows("Einladen") && visible(s, "close", 0)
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
        s.shows(ally) && visible(s, "player-friend", 0) && visible(s, "player-invite", 0)
    })?;
    photograph(host, "spieleraktionen")?;
    click(host, "player-friend", 0)?;
    host.wait_until("friend addition confirmed by the realm", |s| {
        s.shows("Aus Freundesliste entfernen")
    })?;
    click(host, "player-invite", 0)?;
    click(host, "party", 0)?;
    friend.wait_until("invitation from Liora", |s| {
        s.shows(&format!("{leader} lädt dich")) && visible(s, "answer", 0)
    })?;
    photograph(friend, "einladung")?;
    click(friend, "answer", 0)?;
    friend.wait_until("accepted invitation", |s| {
        !visible(s, "answer", 0) && visible(s, "party", 0)
    })?;
    click(friend, "party", 0)?;
    for client in [&*host, &*friend] {
        client.wait_until("both names on a two-person roster", |s| {
            visible(s, "leave", 0) && s.shows("2/4") && s.shows(leader) && s.shows(ally)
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

fn duel_seal(host: &mut Client, friend: &mut Client) -> Result<()> {
    use std::time::Duration;
    // View the town waypoint from west of the fountain. The first forest
    // visit follows the north road selected from the portal's atlas.
    walk(host, -32, 18)?;
    ui::town_waypoint(host)?;
    host.wait_for("forest arrival", Duration::from_secs(60), |s| {
        s.at("/adventure/player/zone") == "Forest" && !s.flag("/adventure/player/paused")
    })?;
    walk(host, 0, 145)?;
    let profile = |client: &Client| -> Result<()> {
        let frame = client.wait_until("party portrait", |s| visible(s, "party-frame", 0))?;
        let (x, y) = ui::matches(&frame, "party-frame", 0)[0].centre();
        client.right_click(at(x, y))
    };
    profile(friend)?;
    click(friend, "player-rally", 0)?;
    friend.wait_until("rally in forest", |s| {
        s.at("/adventure/player/zone") == "Forest"
    })?;
    walk(friend, 35, 162)?;
    ui::inspect_enemy(host, 7, "Schattenspäher", "spaeher", true)?;
    friend.wait_until("optional join", |s| visible(s, "party-pass", 0))?;
    photograph(friend, "beitritt")?;
    click(friend, "party-pass", 0)?;
    host.wait_for("private player hand", Duration::from_secs(90), |s| {
        s.at("/phase") == "Playing" && s.control("Keep").is_some()
    })?;
    photograph(friend, "duellsiegel")?;
    profile(friend)?;
    click(friend, "player-watch", 0)?;
    friend.wait_for("public view", Duration::from_secs(45), |s| {
        s.at("/phase") == "Playing"
            && s.control("Keep").is_none()
            && s.cards_in("hand").next().is_none()
    })?;
    photograph(friend, "zuschauer")
}
