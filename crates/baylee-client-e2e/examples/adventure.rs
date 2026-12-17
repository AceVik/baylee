//! A guest's first journey through the real desktop Adventure.
//! See docs/dev/e2e.md for the dedicated loopback stack and dev-control build.

#[path = "adventure/expedition.rs"]
mod expedition;
#[path = "adventure/frontier.rs"]
mod frontier;
#[path = "adventure/party.rs"]
mod party;
#[path = "adventure/talents.rs"]
mod talents;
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
    Portraits,
    Journey,
    Duel,
    Party,
    Seal,
    Roster,
    Expedition,
    Frontier,
    Highlands,
    Talents,
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let port: u16 = args
        .next()
        .context("pass the local stack's gateway port")?
        .parse()?;
    let mut args = args.peekable();
    let viewport = match args.peek().map(String::as_str) {
        Some("--laptop") => {
            args.next();
            Viewport::LAPTOP
        }
        Some("--small") => {
            args.next();
            Viewport::DESKTOP_FLOOR
        }
        _ => Viewport::FULL_HD,
    };
    let scenario = match (args.next().as_deref(), args.next()) {
        (None, None) => Scenario::Journey,
        (Some("--duel"), None) => Scenario::Duel,
        (Some("--party"), None) => Scenario::Party,
        (Some("--seal"), None) => Scenario::Seal,
        (Some("--portraits"), None) => Scenario::Portraits,
        (Some("--roster"), None) => Scenario::Roster,
        (Some("--expedition"), None) => Scenario::Expedition,
        (Some("--frontier"), None) => Scenario::Frontier,
        (Some("--highlands"), None) => Scenario::Highlands,
        (Some("--talents"), None) => Scenario::Talents,
        _ => {
            bail!(
                "expected a loopback port, optional --laptop or --small and optional --duel, --party, --seal, --portraits, --roster, --expedition, --frontier, --highlands or --talents"
            )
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
        .viewport(viewport)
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
        Scenario::Party => party::run(&binary, &launch, &dir, false),
        Scenario::Seal => party::run(&binary, &launch, &dir, true),
        Scenario::Portraits => visit(&binary, &launch, &dir, portraits),
        Scenario::Talents => visit(&binary, &launch, &dir, talents::run),
        Scenario::Frontier | Scenario::Highlands => visit(&binary, &launch, &dir, |client| {
            frontier::run(client, matches!(scenario, Scenario::Highlands))
        }),
        Scenario::Roster | Scenario::Expedition => visit(&binary, &launch, &dir, |client| {
            expedition::run(client, matches!(scenario, Scenario::Expedition))
        }),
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
        s.at("/adventure/phase") == "Editor"
            && (ui::visible(s, "hero-name", 0) || ui::visible(s, "hero", 0))
    })?;
    Ok(())
}

fn enter(client: &Client) -> Result<Screen> {
    click(client, "enter", 0)?;
    client.wait_for("Sonnenhain", Duration::from_secs(60), |s| {
        s.at("/adventure/player/zone") == "Town" && ui::visible(s, "journal", 0)
    })
}

fn portraits(client: &mut Client) -> Result<()> {
    guest(client, "Arven")?;
    ui::name_hero(client, "Arven")?;
    click(client, "zoom", 0)?;
    click(client, "zoom", 0)?;
    client.wait_until("face framing", |s| s.at("/adventure/zoom") == 4.0)?;
    photograph(client, "portrait")?;
    click(client, "cut-before", 0)?;
    click(client, "beard", 0)?;
    click(client, "face", 0)?;
    client.wait_until("braids", |s| {
        s.at("/adventure/draft/beard") == 7 && s.at("/adventure/draft/style") == 9
    })?;
    photograph(client, "flechtbart")?;
    click(client, "beard", 0)?;
    click(client, "face", 0)?;
    click(client, "cut-before", 0)?;
    photograph(client, "vollbart")?;
    click(client, "gender", 1)?;
    client.wait_until("long waves", |s| {
        s.at("/adventure/draft/beard").is_null() && ui::legible(s, "Lange Wellen")
    })?;
    photograph(client, "wellen")?;
    click(client, "cut-after", 0)?;
    click(client, "face", 1)?;
    photograph(client, "flechtkrone")?;
    click(client, "people", 2)?;
    click(client, "cut-before", 0)?;
    click(client, "cut-before", 0)?;
    click(client, "face", 0)?;
    click(client, "face", 0)?;
    photograph(client, "elfin")?;
    click(client, "sculpt", 0)?;
    ui::slide(client, "sculpt-width", 0.73)?;
    click(client, "sculpt-reset", 0)?;
    client.wait_until("reset facial proportions", |s| {
        s.at("/adventure/draft/sculpt").is_null()
    })?;
    ui::slide(client, "sculpt-jaw", 0.32)?;
    ui::slide(client, "sculpt-cheeks", 0.81)?;
    click(client, "sculpt-after", 0)?;
    ui::slide(client, "sculpt-eye-size", 0.67)?;
    photograph(client, "gesicht")?;
    click(client, "sculpt-after", 0)?;
    ui::slide(client, "sculpt-lips", 0.76)?;
    client.wait_until("sculpted portrait", |s| {
        let offsets = s.at("/adventure/draft/sculpt");
        [1, 3, 4, 11]
            .iter()
            .all(|&i: &usize| offsets[i].as_i64().is_some_and(|x| x != 0))
    })?;
    click(client, "sculpt-back", 0)?;
    click(client, "people", 1)?;
    photograph(client, "katzenvolk")?;
    for (index, key, title) in [
        (4, "Foxfolk", "kitsune"),
        (5, "Riverfolk", "meervolk"),
        (6, "Vampire", "vampir"),
    ] {
        click(client, "people", index)?;
        client.wait_until(key, |s| s.at("/adventure/draft/people") == key)?;
        photograph(client, title)?;
    }
    ui::slide(client, "age", 0.86)?;
    client.wait_until("older vampire", |s| {
        s.at("/adventure/draft/age")
            .as_u64()
            .is_some_and(|age| age > 64)
    })?;
    photograph(client, "alter")?;
    click(client, "people", 3)?;
    click(client, "gender", 0)?;
    click(client, "beard", 0)?;
    client.wait_until("dwarf beard", |s| s.at("/adventure/draft/beard") == 7)?;
    photograph(client, "zwergenbart")?;
    let preview = client.wait_until("older dwarf", |s| {
        s.at("/adventure/draft/people") == "Dwarf"
            && s.at("/adventure/draft/beard") == 7
            && s.at("/adventure/draft/sculpt").is_array()
            && s.at("/adventure/draft/age")
                .as_u64()
                .is_some_and(|age| age > 64)
    })?;
    let town = enter(client)?;
    ensure!(
        town.at("/adventure/player/appearance") == preview.at("/adventure/draft"),
        "realm changed the selected portrait"
    );
    photograph(client, "ankunft")?;
    let window = client.screen()?.window();
    for _ in 0..4 {
        client.scroll(at(window.w * 0.5, window.h * 0.5), 4.)?;
    }
    photograph(client, "fernsicht")?;
    return_to_hub(client)
}

fn create(client: &mut Client) -> Result<()> {
    ui::name_hero(client, "Liora")?;
    photograph(client, "mensch")?;
    click(client, "gender", 0)?;
    client.wait_until("feminine preview", |s| {
        s.at("/adventure/draft/gender") == "Feminine"
    })?;
    photograph(client, "heldin")?;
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
    let selected = json!({"people":"Catfolk", "gender":"Feminine", "skin":1, "hair":1, "eyes":3, "cloak":1, "style":1});
    client.wait_until("all character choices applied", |s| {
        s.at("/adventure/draft") == &selected && s.at("/adventure/starter") == 1
    })?;
    photograph(client, "katzenvolk")?;
    ui::turn_preview(client)?;
    click(client, "zoom", 0)?;
    client.wait_until("portrait zoom", |s| s.at("/adventure/zoom") == 2.0)?;
    photograph(client, "portraet")?;
    let town = enter(client)?;
    ensure!(
        town.at("/adventure/player/appearance") == &selected
            && town.at("/adventure/player/starter") == 1,
        "the created character differs from the preview"
    );
    photograph(client, "sonnenhain")?;
    client.press("Escape")?;
    client.wait_until("menu", |s| ui::visible(s, "resume", 0))?;
    photograph(client, "spielmenue")?;
    click(client, "settings", 0)?;
    client.wait_until("audio", |s| {
        [
            "Dialoge",
            "Gesamtlautstärke",
            "Umgebungsgeräusche",
            "Soundeffekte",
        ]
        .iter()
        .all(|label| ui::legible(s, label))
    })?;
    click(client, "dialogue", 0)?;
    client.wait_until("music and dialogue at half volume", |s| {
        s.nodes()
            .iter()
            .filter(|n| n.text.as_deref() == Some("50 %"))
            .count()
            == 2
    })?;
    photograph(client, "audio")?;
    client.press("Escape")?;
    click(client, "graphics", 0)?;
    client.wait_until("graphics", |s| ui::visible(s, "shadows", 0))?;
    click(client, "bloom", 0)?;
    client.wait_until("bloom at half intensity", |s| ui::legible(s, "50 %"))?;
    photograph(client, "grafik")?;
    client.press("Escape")?;
    click(client, "resume", 0)?;
    client.wait_until("resume exploration", |s| ui::visible(s, "journal", 0))?;
    Ok(())
}

// Exercise the real listing transaction and restore the ring for the duel.
fn town_services(client: &mut Client) -> Result<()> {
    client.press("G")?;
    client.wait_until("guild founding and reputation", |s| {
        s.shows("Gilde gründen") && s.shows("Waldläufer")
    })?;
    photograph(client, "gilde")?;
    click(client, "close", 0)?;
    client.press("H")?;
    client.wait_until("market data received", |s| {
        s.shows("Auktionshaus") && ui::legible(s, "0 / 5") && ui::visible(s, "market-tab", 1)
    })?;
    // The sheet recentres when the listings replace the loading indicator.
    client.settled()?;
    click(client, "market-tab", 1)?;
    click(client, "market-row", 0)?;
    // The price controls move with the order sheet on its first layout.
    client.wait_until("ring price controls", |s| ui::visible(s, "market-price", 5))?;
    client.settled()?;
    click(client, "market-price", 5)?;
    client.wait_until("adjusted buyout price", |s| s.shows("12 Gold"))?;
    photograph(client, "auktionshaus")?;
    click(client, "market-confirm", 0)?;
    client.wait_until("ring held in escrow", |s| {
        s.at("/adventure/player/inventory/0").is_null() && ui::legible(s, "Zurücknehmen")
    })?;
    click(client, "market-row", 0)?;
    click(client, "market-confirm", 0)?;
    client.wait_until("withdrawn listing returned to the bag", |s| {
        s.at("/adventure/player/inventory/0") == "Band" && s.at("/adventure/player/gold") == 7
    })?;
    click(client, "close", 0)
}

fn move_sheet(client: &Client) -> Result<()> {
    // On small displays a wide merchant panel can inherit a conversation's
    // offset and already touch the left margin. Drag towards free space.
    client.settled()?;
    let before = client.wait_until("window header", |s| ui::visible(s, "close", 0))?;
    let close = ui::matches(&before, "close", 0)[0];
    let direction = if close.right() + 58. < before.window().right() {
        1.
    } else {
        -1.
    };
    let (x, y) = (close.x - 86., close.centre().1);
    client.drag(at(x, y), at(x + direction * 58., y + 14.))?;
    client.wait_until("moving the title moves the whole window", |s| {
        ui::matches(s, "close", 0)
            .first()
            .is_some_and(|r| direction * (r.x - close.x) > 12.)
    })?;
    Ok(())
}

fn market(client: &mut Client) -> Result<()> {
    talk(client, 1, "Mira")?;
    move_sheet(client)?;
    photograph(client, "mira")?;
    click(client, "quest-detail", 0)?;
    photograph(client, "mira-quest")?;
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
    client.wait_until("Fen’s stock and one empty starter bag", |s| {
        ui::visible(s, "offers", 0)
            && !ui::legible(s, "Beutel 2")
            && ["Tauring", "Pfadstiefel", "Beutel 1", "0 / 8"]
                .into_iter()
                .all(|label| ui::legible(s, label))
    })?;
    move_sheet(client)?;
    photograph(client, "markt")?;
    click(client, "offers", 0)?;
    client.wait_until("ring purchased", |s| {
        s.at("/adventure/player/inventory/0") == "Band"
            && s.at("/adventure/player/gold") == 7
            && ui::visible(s, "bag-item", 0)
            && ui::legible(s, "1 / 8")
    })?;
    click(client, "close", 0)?;
    town_services(client)?;
    click(client, "inventory", 0)?;
    // The same stop follows the ring from the first bag to the worn
    // socket. Resolve its new position after the realm confirms the swap.
    let ring = |client: &Client| -> Result<_> {
        let screen = client.wait_until("one visible ring", |s| ui::visible(s, "equipment", 0))?;
        let (x, y) = ui::matches(&screen, "equipment", 0)[0].centre();
        client.hover(at(x, y))?;
        Ok((x, y))
    };
    let (x, y) = ring(client)?;
    client.wait_until("ring details in the bag", |s| {
        [
            "Tauring",
            "Normal",
            "Maximale LeP +1",
            "Rechtsklick zum Anlegen",
        ]
        .into_iter()
        .all(|label| ui::legible(s, label))
    })?;
    client.press("Enter")?;
    client.wait_until("inventory chat", |s| ui::visible(s, "chat-send", 0))?;
    client.right_click(at(x, y))?;
    client.wait_until("linked ring stays in its bag", |s| {
        ui::legible(s, "[Tauring]") && s.at("/adventure/player/inventory/0") == "Band"
    })?;
    client.press("Escape")?;
    client.wait_until("back to bag", |s| !ui::visible(s, "chat-send", 0))?;
    client.right_click(at(x, y))?;
    client.wait_until("ring worn and bag slot released", |s| {
        s.at("/adventure/player/equipped/0") == "Band"
            && ui::legible(s, "Angelegt")
            && ui::legible(s, "0 / 8")
    })?;
    ring(client)?;
    client.wait_until("worn ring details", |s| {
        ui::legible(s, "Tauring") && ui::legible(s, "Rechtsklick zum Ablegen")
    })?;
    // Keep the pointer over the socket so the photo includes its details.
    client.settled()?;
    ui::capture(client, "ausruestung")?;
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
    // The ring raises the cap, but swapping equipment cannot heal a hero.
    client.press("C")?;
    client.wait_until("growth sheet with a missing life point", |s| {
        s.at("/adventure/player/life") == 6
            && s.at("/adventure/player/max_life") == 7
            && ui::visible(s, "growth-rest", 0)
    })?;
    photograph(client, "talente")?;
    // The guest is level one. Inspecting the outer branches and runes is
    // available before the first point and must not mutate the hero.
    let hero = client.screen()?.at("/adventure/player").clone();
    click(client, "growth-node", 33)?; // Archmage
    client.wait_until("mastery connects both arms", |s| {
        ui::visible(s, "growth-parent", 29) && ui::visible(s, "growth-parent", 30)
    })?;
    photograph(client, "meisterschaft")?;
    click(client, "growth-plan", 0)?;
    click(client, "growth-plan-path", 33)?;
    click(client, "growth-node", 41)?;
    click(client, "growth-plan-path", 41)?;
    click(client, "growth-node", 32)?;
    click(client, "growth-learn", 32)?;
    client.wait_until("a two-mastery plan", |s| {
        ui::legible(s, "Meisterschaft   2 / 2")
    })?;
    photograph(client, "build")?;
    click(client, "growth-node", 34)?; // Survival socket
    click(client, "growth-learn", 34)?;
    click(client, "growth-rune", 1)?;
    client.wait_until("socket previews its matching rune", |s| {
        ui::legible(s, "Resonanz") && ui::visible(s, "growth-rune-out", 0)
    })?;
    click(client, "growth-zoom", 2)?;
    click(client, "growth-zoom", 2)?;
    photograph(client, "runensockel")?;
    click(client, "growth-zoom", 1)?;
    click(client, "growth-plan", 0)?;
    client.wait_until("preview ended", |s| ui::visible(s, "growth-rest", 0))?;
    ensure!(
        client.screen()?.at("/adventure/player") == &hero,
        "browsing talents modified the character"
    );
    click(client, "growth-rest", 0)?;
    client.wait_until("town rest fills the new life cap", |s| {
        s.at("/adventure/player/life") == 7
    })?;
    click(client, "close", 0)?;
    to_forest(client)?;
    if duel {
        encounter(client).context("solo forest encounter")?;
    } else {
        sell_at_sols(client).context("card and equipment sales")?;
    }
    return_to_hub(client)
}

// Make a second trip through the private gate. The first reward covers
// Sol's card price. The ring must leave the paper doll before it can sell.
fn sell_at_sols(client: &mut Client) -> Result<()> {
    client.press("T")?;
    client.wait_until("back in town with the reward", |s| {
        s.at("/adventure/player/zone") == "Town"
            && s.at("/adventure/player/gold") == 13
            && !s.flag("/adventure/player/paused")
    })?;
    click(client, "inventory", 0)?;
    click(client, "equipment", 0)?;
    client.wait_until("ring back in the first bag", |s| {
        s.at("/adventure/player/equipped/0").is_null()
            && s.at("/adventure/player/inventory/0") == "Band"
    })?;
    click(client, "close", 0)?;
    walk(client, 32, 18)?;
    talk(client, 4, "Sol")?;
    client.wait_until("Sol offers cards but no starter cards can be sold", |s| {
        ui::visible(s, "offers", 4) && !ui::visible(s, "sell-card", 1)
    })?;
    click(client, "offers", 4)?;
    client.wait_until("one spare Treetop Village", |s| {
        s.at("/adventure/player/gold") == 2
            && ui::visible(s, "sell-card", 1)
            && ui::legible(s, "×1")
    })?;
    click(client, "sell-card", 1)?;
    photograph(client, "kartenverkauf")?;
    click(client, "sell", 0)?;
    client.wait_until("the spare copy sold exactly once", |s| {
        s.at("/adventure/player/gold") == 4 && !ui::visible(s, "sell-card", 1)
    })?;
    click(client, "bag-item", 0)?;
    photograph(client, "ringverkauf")?;
    click(client, "sell", 0)?;
    client.wait_until("ring sold and empty bag", |s| {
        s.at("/adventure/player/gold") == 6
            && s.at("/adventure/player/inventory/0").is_null()
            && !ui::visible(s, "sell", 0)
    })?;
    click(client, "close", 0)
}

fn to_forest(client: &mut Client) -> Result<()> {
    for z in [-55, -108] {
        walk(client, 0, z)?;
    }
    photograph(client, "bruecke")?;
    walk(client, 0, -160)?;
    talk(client, 2, "Juna")?;
    photograph(client, "juna")?;
    click(client, "quest-detail", 0)?;
    photograph(client, "juna-quest")?;
    click(client, "quests", 0)?;
    client.wait_until("Juna pays the reward and offers the next quest", |s| {
        s.at("/adventure/player/completed/0") == 1
            && s.at("/adventure/player/gold") == 13
            && s.at("/adventure/player/xp") == 50
            && s.at("/adventure/player/active").is_null()
            && s.at("/adventure/dialogue") == 2
            && ui::visible(s, "quests", 0)
            && ui::legible(s, "Auftrag annehmen")
    })?;
    photograph(client, "folgeauftrag")?;
    click(client, "quests", 0)?;
    client.wait_until("forest quest accepted", |s| {
        s.at("/adventure/player/active") == 2 && s.at("/adventure/dialogue").is_null()
    })?;
    // Keep the north road closer than Juna for the interaction key.
    walk(client, 12, -194)?;
    client.wait_until("at the forest gate", |s| {
        s.flag("/adventure/player/near_exit")
    })?;
    client.press("E")?;
    client.wait_until("Whisperwood", |s| {
        s.at("/adventure/player/zone") == "Forest" && !s.flag("/adventure/player/paused")
    })?;
    photograph(client, "fluesterwald")?;
    town_portal(client).context("private return portal")
}

fn town_portal(client: &mut Client) -> Result<()> {
    let before = client.wait_until("recall available outside town", |s| {
        ui::visible(s, "town-portal", 0) && s.at("/adventure/player/zone") == "Forest"
    })?;
    let away = before.at("/adventure/player");
    click(client, "town-portal", 0)?;
    client.wait_until("the town portal opens beside the traveller", |s| {
        s.at("/adventure/player/zone") == "Town"
            && !s.flag("/adventure/player/paused")
            && ui::visible(s, "town-portal", 0)
    })?;
    photograph(client, "stadtportal")?;
    client.press("T")?;
    let after = client.wait_until("return through the portal to Whisperwood", |s| {
        s.at("/adventure/player/zone") == "Forest"
            && !s.flag("/adventure/player/paused")
            && ui::visible(s, "town-portal", 0)
    })?;
    let returned = after.at("/adventure/player");
    for field in [
        "at",
        "active",
        "completed",
        "equipped",
        "gold",
        "xp",
        "life",
        "max_life",
    ] {
        ensure!(
            away[field] == returned[field],
            "portal round trip changed {field}"
        );
    }
    Ok(())
}

fn return_to_hub(client: &Client) -> Result<()> {
    click(client, "menu", 0)?;
    click(client, "exit", 0)?;
    client.wait_until("back in the hub", |s| {
        s.at("/adventure").is_null() && s.control("Hub(Adventure)").is_some()
    })?;
    Ok(())
}

fn encounter(client: &mut Client) -> Result<()> {
    // Click the neutral scout once, even if still outside interaction range.
    walk(client, 0, 145)?;
    ui::inspect_enemy(client, 7, "Schattenspäher", "schattenspaeher", true)?;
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
            && table.at("/view/seats/0/life") == 7
            && table.at("/view/seats/1/life") == 5,
        "the rested hero and the forest scout must start at seven and five life respectively"
    );
    photograph(client, "duell")?;
    // Turn zero is an unscored technical closure. Wait until both seats
    // have finished their opening choices before testing a scored loss.
    client.click(press("Keep"))?;
    client.wait_until("a scored turn after the opening hand", |s| {
        s.control("Keep").is_none()
            && s.at("/view/turn").as_u64().is_some_and(|turn| turn > 0)
            && s.at_rest()
    })?;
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
                && s.at("/adventure/player/gold") == 13
                && s.at("/adventure/player/life") == 6
                && s.at("/adventure/player/max_life") == 7
                && s.at("/adventure/player/xp") == 50
                && ui::visible(s, "journal", 0)
        },
    )?;
    photograph(client, "rueckkehr")
}
