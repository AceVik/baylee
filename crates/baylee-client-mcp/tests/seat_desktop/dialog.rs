//! Waiting-room setup is modal. The in-game replacement stays in Settings.
use super::{Invitation, Value, json};
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use std::{path::Path, time::Duration};

const CLOSE: &str = "Room(Mcp(Close))";

fn setup(seat: u8) -> String {
    format!("Room(Mcp(Setup({seat})))")
}

fn opened(client: &Client, seat: u8) -> Result<Screen> {
    // Check that the prompt is available without touching the real clipboard.
    let prompt = format!("Room(Mcp(CopyPrompt({seat})))");
    client.wait_until("the selected chair's setup dialog", |s| {
        s.control(CLOSE).is_some() && s.control(&prompt).is_some()
    })?;
    client.steady_control(CLOSE)
}

fn reopen(client: &Client, seat: u8) -> Result<Screen> {
    let button = setup(seat);
    client.wait_until("the chair's setup button", |s| s.control(&button).is_some())?;
    client.click(press(button))?;
    opened(client, seat)
}

fn closed(client: &Client, seat: u8) -> Result<()> {
    let button = setup(seat);
    client.wait_until("the paired chair after closing setup", |s| {
        s.control(CLOSE).is_none() && s.control(&button).is_some() && !s.shows("--mcp-seat ")
    })?;
    Ok(())
}

fn close(client: &Client, seat: u8) -> Result<()> {
    client.click(press(CLOSE))?;
    closed(client, seat)
}

pub(super) fn invite(
    client: &mut Client,
    seat: u8,
    previous: &[&Invitation],
) -> Result<Invitation> {
    let menu = format!("Shared(OpenMenu(Seat({seat})))");
    client.wait_until("the chair menu", |s| s.control(&menu).is_some())?;
    client.click(press(menu))?;
    let option = "Pair an MCP agent";
    let screen = client.wait_until("the MCP pairing menu", |s| s.shows(option))?;
    ensure!(!screen.shows("private bug reports"));
    if seat == 1 && previous.is_empty() {
        client.screenshot("01-seat-menu")?;
    }
    client.click(label(option))?;
    opened(client, seat)?;
    let invite = read_invite(client, seat, previous)?;
    let prefix = format!("codex mcp add baylee-p{} ", seat + 1);
    client.wait_until("Codex registration for this chair", |s| s.shows(&prefix))?;
    if seat == 1 && previous.is_empty() {
        client.screenshot("mcp-chair-setup")?;
    }
    close(client, seat)?;
    Ok(invite)
}

pub(super) fn read_invite(
    client: &Client,
    seat: u8,
    previous: &[&Invitation],
) -> Result<Invitation> {
    let find_id = |screen: &Screen| {
        screen
            .texts()
            .flat_map(str::lines)
            .filter_map(|line| line.rsplit_once("--mcp-seat "))
            .map(|(_, tail)| tail.trim().trim_matches('\''))
            .find(|id| {
                let mut fields = id.split('.');
                fields
                    .next()
                    .is_some_and(|s| uuid::Uuid::parse_str(s).is_ok())
                    && fields.next().and_then(|s| s.parse::<u8>().ok()) == Some(seat)
                    && fields
                        .next()
                        .is_some_and(|s| s.parse::<u64>().is_ok_and(|n| n != 0))
                    && fields.next().is_none()
                    && !previous.iter().any(|invite| invite.0 == *id)
            })
            .map(str::to_owned)
    };
    let setup = client.wait_until("the new public companion address", |s| find_id(s).is_some())?;
    Ok(Invitation(find_id(&setup).context("new invitation")?))
}

/// Check each displayed registration against the same public address and
/// the same absolute executable. Never run shell text obtained from the UI.
pub(super) fn examples(client: &mut Client, invite: &Invitation) -> Result<()> {
    let screen = reopen(client, 1)?;
    let sep = if cfg!(windows) { "'--'" } else { "--" };
    let prefix = format!("codex mcp add baylee-p2 {sep} ");
    let command = screen
        .texts()
        .flat_map(str::lines)
        .find_map(|line| line.strip_prefix(&prefix))
        .context("Codex companion command after reopening")?;
    let (executable, id) = command
        .rsplit_once(" --mcp-seat ")
        .context("companion arguments")?;
    ensure!(
        id.trim_matches('\'') == invite.0,
        "a reopened pairing changed its address"
    );
    let bin = executable
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .context("quoted executable")?;
    ensure!(
        Path::new(bin).is_absolute(),
        "relative companion executable"
    );
    let invoke = if cfg!(windows) { "& " } else { "" };
    let choose = |tab: &str| client.click(press(format!("Room(Mcp(Choose({tab})))")));
    choose("Claude")?;
    let claude = format!("claude mcp add --transport stdio baylee-p2 {sep} {command}");
    client.wait_until("Claude's stdio registration", |s| s.shows(&claude))?;
    choose("Agy")?;
    let agy = format!("agy mcp add baylee-p2 {sep} {command}");
    client.wait_until("Antigravity registration", |s| s.shows(&agy))?;
    choose("Gemini")?;
    let gemini = format!("gemini mcp add baylee-p2 {executable} {sep} --mcp-seat {id}");
    client.wait_until("Gemini CLI registration", |s| s.shows(&gemini))?;
    choose("Stdio")?;
    let stdio = format!("{invoke}{command}");
    client.wait_until("the standalone stdio command", |s| {
        s.texts().flat_map(str::lines).any(|line| line == stdio)
    })?;
    choose("Json")?;
    let screen = client.wait_until("the JSON registration", |s| s.shows("\"mcpServers\""))?;
    let config = screen
        .texts()
        .filter(|s| s.contains("\"mcpServers\""))
        .find_map(|line| {
            serde_json::from_str::<Value>(line)
                .ok()
                .filter(|value| value["mcpServers"].is_object())
        })
        .context("parseable MCP server configuration")?;
    let server = &config["mcpServers"]["baylee-p2"];
    let bin = server["command"].as_str().context("JSON executable")?;
    let expected = std::env::var_os("BAYLEE_E2E_CLIENT").context("dev-control client binary")?;
    ensure!(
        Path::new(bin).is_absolute()
            && Path::new(bin).canonicalize()? == Path::new(&expected).canonicalize()?
    );
    ensure!(
        config
            == json!({"mcpServers":{"baylee-p2":{
                "command":bin,"args":["--mcp-seat",&invite.0]
            }}}),
        "unexpected registration fields or arguments"
    );
    choose("Codex")?;
    let codex = format!("{prefix}{command}");
    let screen = client.wait_until("the original Codex registration", |s| s.shows(&codex))?;
    ensure!(screen.shows("seat_deck_set") && screen.shows("setup_only=true"));
    // At maximum scroll the last step must still be in the viewport.
    // Measuring long paths at min-content width used to leave blank space.
    let (x, y) = screen.window().centre();
    client.scroll(at(x, y), 100.)?;
    client.wait_until("approval instructions at the end of the sheet", |s| {
        s.nodes().iter().enumerate().any(|(i, node)| {
            !node.hidden
                && node
                    .text
                    .as_deref()
                    .is_some_and(|t| t.contains("Approve only your own agent"))
                && s.clipped_by(i).is_none()
        })
    })?;
    client.screenshot("mcp-chair-scroll-end")?;
    close(client, 1)
}

fn request(client: &Client, seat: u8, limit: Duration) -> Result<String> {
    let prefix = format!("Room(Mcp(Approve({seat}, ");
    let screen = client.wait_for("a companion requests approval", limit, |s| {
        s.shows("Approve instance ") && s.controls().iter().any(|c| c.press.starts_with(&prefix))
    })?;
    ensure!(!screen.shows("private bug reports"));
    let mut buttons = screen
        .controls()
        .iter()
        .filter(|c| c.press.starts_with(&prefix));
    let button = buttons.next().context("instance approval button")?;
    ensure!(buttons.next().is_none(), "ambiguous approval");
    let instance = button
        .press
        .strip_prefix(&prefix)
        .and_then(|s| s.strip_suffix(")))"))
        .context("approval instance")?;
    ensure!(
        uuid::Uuid::parse_str(instance).is_ok() && screen.shows(instance),
        "the visible request must identify the instance being approved"
    );
    Ok(button.press.clone())
}

pub(super) fn approve(client: &mut Client, seat: u8, limit: Duration) -> Result<()> {
    reopen(client, seat)?;
    let button = request(client, seat, limit)?;
    if seat == 1 {
        client.steady_control(CLOSE)?;
        client.screenshot("02-approve-instance")?;
        // Esc must dismiss only the dialog, retaining this exact pending UUID.
        client.press("Escape")?;
        closed(client, seat)?;
        let screen = reopen(client, seat)?;
        ensure!(
            screen.control(&button).is_some(),
            "the pending request was lost"
        );
    }
    client.click(press(&button))?;
    client.wait_until("the grant was applied in the open setup dialog", |s| {
        s.control(CLOSE).is_some() && s.control(&button).is_none()
    })?;
    close(client, seat)
}

pub(super) fn approve_live(client: &Client) -> Result<()> {
    let button = request(client, 1, Duration::from_secs(30))?;
    client.click(press(button))
}

pub(super) fn show_ready(client: &mut Client, invite: &Invitation) -> Result<()> {
    reopen(client, 1)?;
    client.wait_until("the paired instance's ready dialog", |s| {
        s.shows(&invite.0) && s.texts().any(|t| t == "Ready") && !s.shows("Approve instance ")
    })?;
    client.screenshot("mcp-chair-ready")?;
    close(client, 1)
}
