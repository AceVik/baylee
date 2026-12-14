//! A guest's first journey through the real desktop Adventure.
//! See docs/dev/e2e.md for the dedicated loopback stack and dev-control build.

#[path = "adventure/expedition.rs"]
mod expedition;
#[path = "adventure/party.rs"]
mod party;
#[path = "adventure/ui.rs"]
mod ui;

use anyhow::Context as _;
use baylee_client_e2e::{Devctl, prelude::*};
use serde_json::json;
use std::{
    env, fs,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use ui::{click, photograph, talk, walk};

enum Scenario {
    Journey,
    Duel,
    Party,
    Expedition,
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let port: u16 = args
        .next()
        .context("pass the local stack's gateway port")?
        .parse()?;
    let scenario = match (args.next().as_deref(), args.next()) {
        (None, None) => Scenario::Journey,
        (Some("--duel"), None) => Scenario::Duel,
        (Some("--party"), None) => Scenario::Party,
        (Some("--expedition"), None) => Scenario::Expedition,
        _ => {
            bail!("expected the loopback port followed by optional --duel, --party or --expedition")
        }
    };
    let gateway = Devctl::new(port);
    let timeout = Duration::from_secs(5);
    let info = gateway
        .get("info", timeout)
        .context("checking guest gateway")?;
    ensure!(
        (info["name"] == format!("Baylee Adventure · {port}")
            || info["name"] == "Baylee Local Dev")
            && info["guests"] == true
            && info["auth_mode"] == "guests",
        "expected the private guest-only loopback stack"
    );
    ensure!(
        info["terms"].is_null(),
        "start the disposable stack with BAYLEE_TERMS_PATH=off"
    );
    let health = gateway.get("health", timeout)?;
    ensure!(
        health["world"]["online"] == true
            && health["world"]["workers"].as_u64().is_some_and(|n| n > 0),
        "the stack needs --world and a ready realm with a worker"
    );

    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let previews = root.join("target/world-preview");
    fs::create_dir_all(&previews)?;
    let run = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let dir = previews.join(format!("run-{run}-{}", std::process::id()));
    fs::create_dir(&dir)?;
    eprintln!("Adventure artifacts in {}", dir.display());

    let origin = format!("http://127.0.0.1:{port}");
    let launch = Launch::new()
        .viewport(Viewport::FULL_HD)
        .lang("de")
        .setting("gateways", json!([origin]))
        .env("BAYLEE_GATEWAY", &origin)
        .env("BAYLEE_DEV_WORLD_GATEWAY", &origin)
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", "http://127.0.0.1:9")
        .env("BAYLEE_GAME", "")
        .env("BAYLEE_SEAT_TOKEN", "")
        .env("BAYLEE_REPLAY", "");
    let binary = stage_client(&dir)?;
    // Keep an unrelated checkout's .env out of the seat handover too.
    env::set_current_dir(&dir)?;
    let result = match scenario {
        Scenario::Party => party::run(&binary, &launch, &dir),
        Scenario::Expedition => visit(&binary, &launch, &dir, expedition::run),
        Scenario::Journey | Scenario::Duel => visit(&binary, &launch, &dir, |client| {
            journey(client, matches!(scenario, Scenario::Duel))
        }),
    };
    fs::remove_file(binary).context("removing the staged client")?;
    result
}

fn visit(
    binary: &Path,
    launch: &Launch,
    dir: &Path,
    test: impl FnOnce(&mut Client) -> Result<()>,
) -> Result<()> {
    let result = Client::start(binary, launch, dir).and_then(|client| drive(client, test));
    // A guest's normal profile remembers its session. Never keep it beside
    // the screenshots after this run, even on an assertion failure.
    for subdir in ["config", "cache", "data"] {
        let path = dir.join(subdir);
        if path.try_exists()? {
            fs::remove_dir_all(&path).with_context(|| format!("removing {}", path.display()))?;
        }
    }
    result
}

/// Keep the executable stable if another Cargo build finishes mid-run.
fn stage_client(dir: &Path) -> Result<PathBuf> {
    let name = format!("baylee-client{}", env::consts::EXE_SUFFIX);
    let source = if let Some(binary) = env::var_os("BAYLEE_E2E_CLIENT") {
        PathBuf::from(binary)
    } else {
        env::current_exe()?
            .ancestors()
            .nth(2)
            .context("could not find the example's build profile")?
            .join(&name)
    };
    let staged = dir.join(name);
    fs::copy(&source, &staged).with_context(|| {
        format!(
            "stage {} (build with --features dev-control)",
            source.display()
        )
    })?;
    Ok(staged)
}

fn drive(mut client: Client, test: impl FnOnce(&mut Client) -> Result<()>) -> Result<()> {
    let pid = client.pid().context("missing client PID")?;
    eprintln!("Driving passive client {pid}.");
    let outcome = catch_unwind(AssertUnwindSafe(|| test(&mut client)));
    if !matches!(outcome, Ok(Ok(()))) {
        if let Ok(screen) = client.screen() {
            client.keep("failure", &screen);
        }
        let _ = client.screenshot("failure");
    }
    client
        .close()
        .context("confirming client exit and closed harness port")?;
    eprintln!("Client {pid} exited and its port is closed.");
    outcome.map_err(|_| anyhow::anyhow!("the driver panicked"))?
}

fn guest(client: &mut Client, name: &str) -> Result<()> {
    // The isolated settings contain exactly one saved address. The framework
    // also refuses clicks on gateway rows without their own delete button.
    let shortcut = "Front(StackGateway { save: false })";
    for action in ["Front(WithoutAccount)", shortcut, "Front(GuestFace)"] {
        let screen = client.wait_until(action, |s| {
            s.at_rest()
                && s.control(action).is_some()
                && (action != shortcut
                    || (s.control("Front(ForgetGateway(0))").is_some()
                        && (s.shows("Baylee Adventure") || s.shows("Baylee Local Dev"))))
        })?;
        if action == shortcut {
            ensure!(
                screen.at("/account/saved_gateway_count") == 1,
                "expected one local gateway"
            );
            screen.expect_shows("Abenteuer · 127.0.0.1:")?;
            photograph(client, "gateway")?;
        }
        client.click(press(action))?;
    }
    client.wait_until("guest form", |s| {
        s.at_rest() && s.control("Shared(Focus(GuestName))").is_some()
    })?;
    client.type_text(name)?;
    client.click(press("Front(Submit)"))?;
    client.wait_until("guest authenticated and Adventure available", |s| {
        s.flag("/account/gateway_authenticated")
            && !s.flag("/account/offline")
            && !s.flag("/account/entrance_active")
            && !s.flag("/account/journey_active")
            && s.control("Hub(Adventure)").is_some()
    })?;
    photograph(client, "abenteuer")?;
    open_adventure(client)
}

fn open_adventure(client: &Client) -> Result<()> {
    client.click(press("Hub(Adventure)"))?;
    client.wait_for("character selection", Duration::from_secs(60), |s| {
        s.at("/adventure/phase") == "Editor" && ui::visible(s, "enter", 0)
    })?;
    Ok(())
}

fn enter(client: &Client) -> Result<Screen> {
    click(client, "enter", 0)?;
    client.wait_for("Sonnenhain", Duration::from_secs(60), |s| {
        s.at("/adventure/player/zone") == "Town" && ui::visible(s, "journal", 0)
    })
}

fn create(client: &mut Client) -> Result<()> {
    photograph(client, "mensch")?;
    for (index, people, picture) in [(2, "Elf", "elf"), (3, "Dwarf", "zwerg")] {
        click(client, "people", index)?;
        client.wait_until(people, |s| s.at("/adventure/draft/people") == people)?;
        photograph(client, picture)?;
    }
    for (name, index) in [
        ("people", 1),
        ("skin", 1),
        ("hair", 1),
        ("eyes", 3),
        ("cloak", 1),
        ("cut-after", 0),
        ("deck-after", 0),
    ] {
        click(client, name, index)?;
    }
    let selected = json!({"people":"Catfolk", "skin":1, "hair":1, "eyes":3, "cloak":1, "style":1});
    client.wait_until("all character choices applied", |s| {
        s.at("/adventure/draft") == &selected && s.at("/adventure/starter") == 1
    })?;
    photograph(client, "katzenvolk")?;
    click(client, "zoom", 0)?;
    client.wait_until("portrait zoom", |s| s.at("/adventure/zoom") == 2.0)?;
    photograph(client, "portraet")?;
    let town = enter(client)?;
    ensure!(
        town.at("/adventure/player/appearance") == &selected
            && town.at("/adventure/player/starter") == 1,
        "the created character differs from the preview"
    );
    photograph(client, "sonnenhain")
}

fn market(client: &mut Client) -> Result<()> {
    talk(client, 1, "Mira")?;
    photograph(client, "mira")?;
    click(client, "quests", 0)?;
    client.wait_until("Mira's bridge quest accepted", |s| {
        s.at("/adventure/player/active") == 1
    })?;
    client.press("M")?;
    client.wait_until("active objective on the region map", |s| {
        s.shows("Auftragsziel") && s.shows("Karte")
    })?;
    photograph(client, "auftragskarte")?;
    client.press("M")?;
    client.wait_until("back at the fountain", |s| !s.shows("Auftragsziel"))?;
    // Click a clear path to the west of the fountain before targeting Fen.
    walk(client, -32, 18)?;
    talk(client, 3, "Fen")?;
    photograph(client, "markt")?;
    click(client, "offers", 0)?;
    client.wait_until("ring purchased", |s| {
        s.at("/adventure/player/inventory/0") == "Band" && s.at("/adventure/player/gold") == 7
    })?;
    click(client, "close", 0)?;
    click(client, "inventory", 0)?;
    click(client, "equipment", 0)?;
    client.wait_until("ring equipped", |s| {
        s.at("/adventure/player/equipped/0") == "Band"
            && ui::legible(s, "Laternenamulett")
            && ui::legible(s, "Pfadstiefel")
    })?;
    photograph(client, "ausruestung")?;
    click(client, "close", 0)?;
    click(client, "chat-log", 0)?;
    client.wait_until("purchase and equipment in the log", |s| {
        ui::legible(s, "Gold gekauft") && ui::legible(s, "Tauring angelegt")
    })?;
    photograph(client, "protokoll")
}

fn journey(client: &mut Client, duel: bool) -> Result<()> {
    guest(client, "Liora").context("guest entry")?;
    create(client).context("character creation")?;
    market(client).context("first quest and purchase")?;
    to_forest(client)?;
    if duel {
        encounter(client).context("solo forest encounter")?;
    }
    return_to_hub(client)
}

fn to_forest(client: &mut Client) -> Result<()> {
    for z in [-55, -108] {
        walk(client, 0, z)?;
    }
    photograph(client, "bruecke")?;
    walk(client, 0, -160)?;
    talk(client, 2, "Juna")?;
    photograph(client, "juna")?;
    click(client, "quests", 0)?;
    client.wait_until("quest completed and reward received", |s| {
        s.at("/adventure/player/completed/0") == 1 && s.at("/adventure/player/gold") == 12
    })?;
    talk(client, 2, "Juna")?;
    click(client, "quests", 0)?;
    client.wait_until("forest quest accepted", |s| {
        s.at("/adventure/player/active") == 2
    })?;
    walk(client, 0, -210)?;
    client.wait_until("at the forest gate", |s| {
        s.flag("/adventure/player/near_exit")
    })?;
    click(client, "interact", 0)?;
    client.wait_until("Whisperwood", |s| {
        s.at("/adventure/player/zone") == "Forest" && !s.flag("/adventure/player/paused")
    })?;
    photograph(client, "fluesterwald")
}

fn return_to_hub(client: &Client) -> Result<()> {
    click(client, "exit", 0)?;
    client.wait_until("back in the hub", |s| {
        s.at("/adventure").is_null() && s.control("Hub(Adventure)").is_some()
    })?;
    Ok(())
}

fn encounter(client: &mut Client) -> Result<()> {
    // Both endpoints of the scout's patrol are within interaction range
    // here, even if it moves while the player studies the dialogue.
    // Click beyond the portal's raised silhouette on the way out.
    walk(client, 0, 145)?;
    walk(client, 2, 121)?;
    click(client, "interact", 0)?;
    client.wait_until("challenge the shadow scout", |s| {
        s.at("/adventure/dialogue") == 7 && s.shows("Duell beginnen")
    })?;
    photograph(client, "schattenspaeher")?;
    click(client, "interact", 0)?;
    let table = client.wait_for("hosted opening hand", Duration::from_secs(90), |s| {
        s.at("/adventure/phase") == "Duel"
            && s.at("/phase") == "Playing"
            && s.at_rest()
            && s.control("Keep").is_some()
            && s.cards_in("hand").next().is_some()
    })?;
    ensure!(
        table.at("/view/seat") == 0
            && table
                .at("/view/seats")
                .as_array()
                .is_some_and(|seats| seats.len() == 2)
            && table.at("/view/seats/0/life") == 13,
        "expected the ring to give the human player 13 life at a two-seat table"
    );
    photograph(client, "duell")?;
    client.click(press("ToggleGameMenu"))?;
    client.wait_until("concede in the table menu", |s| {
        s.control("Concede").is_some()
    })?;
    client.click(press("Concede"))?;
    client.wait_until("concession confirmation", |s| s.shows("Nochmal drücken"))?;
    client.click(press("Concede"))?;
    client.wait_for(
        "return to Adventure after concession",
        Duration::from_secs(45),
        |s| {
            s.at("/phase") == "Finished"
                && s.shows("Zurück in die Welt")
                && s.control("End(Leave)").is_some()
        },
    )?;
    photograph(client, "duellende")?;
    // Both the lobby and table control lists contain this one exit. Its
    // visible label provides one unambiguous target across the two lists.
    client.click(text("Zurück in die Welt"))?;
    client.wait_for(
        "the same character back in the forest",
        Duration::from_secs(45),
        |s| {
            s.at("/adventure/player/zone") == "Forest"
                && s.at("/adventure/player/equipped/0") == "Band"
                && s.at("/adventure/player/completed/0") == 1
                && s.at("/adventure/player/active") == 2
                && s.at("/adventure/player/gold") == 12
                && ui::visible(s, "journal", 0)
        },
    )?;
    photograph(client, "rueckkehr")
}
