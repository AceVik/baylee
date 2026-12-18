//! Two adventurers on one guest profile. Only the first edits a deck,
//! meets the townsfolk and wears the merchant's mantle.
use super::{enter, guest, open_adventure, return_to_hub, to_forest, ui};
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use serde_json::{Value, json};
use std::time::Duration;
use ui::{click, legible, photograph, talk, visible, walk};

const ELF: &str = "Sivra";
const DWARF: &str = "Torven";

pub(super) fn run(client: &mut Client, visit_vault: bool) -> Result<()> {
    guest(client, "Liora").context("guest entry")?;
    create(client, ELF).context("first named hero")?;
    let first = client.screen()?;
    let original = first.at("/adventure/player/appearance");
    let starters = first.at("/adventure/player/decks");
    steer(client).context("keyboard steering")?;
    revisit(client).context("Mira's return greeting")?;
    let edited = decks(client).context("deck editor and bar")?;
    mantle(client).context("merchant and paper doll")?;
    let destination = if visit_vault {
        to_forest(client).context("town gate")?;
        dungeon(client).context("expedition into the vault")?;
        "Dungeon"
    } else {
        "Town"
    };
    return_to_hub(client)?;
    open_adventure(client)?;
    client.wait_until("saved elf on the roster", |s| {
        visible(s, "hero", 0) && legible(s, ELF)
    })?;
    ui::turn_preview(client)?;
    photograph(client, "heldenauswahl")?;
    click(client, "hero-new", 0)?;
    create(client, DWARF).context("second named hero")?;
    ensure!(
        client.screen()?.at("/adventure/player/decks") == starters,
        "the second adventurer did not receive independent starter lists"
    );
    return_to_hub(client)?;
    open_adventure(client)?;
    client.wait_until("both names on one roster", |s| {
        visible(s, "hero", 1) && legible(s, ELF) && legible(s, DWARF)
    })?;
    photograph(client, "beide-helden")?;
    // The order can depend on the last visit. Select by the rendered name.
    client.click(text(ELF))?;
    client.wait_until("the elf's preview", |s| {
        s.at("/adventure/draft/people") == "Elf"
    })?;
    click(client, "enter", 0)?;
    client.wait_for(
        "the first hero's saved progress",
        Duration::from_secs(60),
        |s| {
            let player = s.at("/adventure/player");
            player["zone"] == destination
                && &player["appearance"] == original
                && player["equipped"][0] == "Mantle"
                && player["met"][0] == 1
                && edited_deck(player, &edited)
                && legible(s, ELF)
                && visible(s, "journal", 0)
        },
    )?;
    photograph(client, "wiederkehr")?;
    return_to_hub(client)
}

fn create(client: &mut Client, name: &str) -> Result<()> {
    ui::name_hero(client, name)?;
    let (people, direction, expected, portrait, scene) = match name {
        ELF => (
            2,
            0,
            json!({"people":"Elf","gender":"Feminine","face":7,"physique":1}),
            "sivra",
            "brunnen",
        ),
        DWARF => (
            3,
            1,
            json!({"people":"Dwarf","gender":"Masculine","face":1,"physique":2}),
            "torven",
            "neuanfang",
        ),
        _ => bail!("unknown adventurer"),
    };
    if name == ELF {
        click(client, "gender", 0)?;
    }
    for (stop, index) in [
        ("people", people),
        ("face", direction),
        ("build", 1 - direction),
        ("cut-after", 0),
        ("eyes", 3),
        ("cloak", 2),
    ] {
        click(client, stop, index)?;
    }
    let tall = name == ELF;
    ui::slide(client, "height", if tall { 0.81 } else { 0.25 })?;
    ui::slide(client, "fullness", if tall { 0.32 } else { 0.85 })?;
    let editor = client.wait_until("named preview with the chosen face and build", |s| {
        let preview = s.at("/adventure/draft");
        legible(s, name)
            && ["people", "gender", "face", "physique"]
                .iter()
                .all(|&key| preview[key] == expected[key])
            && preview["style"] == 1
            && preview["eyes"] == 3
            && preview["cloak"] == 2
            && preview["height"]
                .as_i64()
                .is_some_and(|v| if tall { v > 10 } else { v < -8 })
            && preview["fullness"]
                .as_i64()
                .is_some_and(|v| if tall { v < -10 } else { v > 25 })
    })?;
    photograph(client, portrait)?;
    let town = enter(client)?;
    let player = town.at("/adventure/player");
    ensure!(
        player["appearance"] == *editor.at("/adventure/draft")
            && player["level"] == 1
            && player["xp"] == 0
            && player["gold"] == 12
            && player["met"] == json!([])
            && player["equipped"] == json!([])
            && player["inventory"] == json!([])
            && expected_replacement(player).is_some(),
        "expected the chosen appearance and an independent new character"
    );
    client.wait_until("hero name on the plaza", |s| legible(s, name))?;
    photograph(client, scene)
}

/// A tap may begin and end between two realm ticks. Hold until the
/// server confirms movement, releasing even if the check failed.
fn hold(client: &Client, key: &str, arrived: impl Fn(&Screen) -> bool) -> Result<()> {
    client
        .devctl()
        .post("key", &json!({"name":key,"hold":true}))?;
    let moved = client.wait_for(key, Duration::from_secs(8), arrived);
    client
        .devctl()
        .post("key", &json!({"name":key,"release":true}))?;
    moved?;
    Ok(())
}

fn steer(client: &Client) -> Result<()> {
    // The camera is oblique. Check the dominant ground axis for each
    // screen-relative heading, walking away from the fountain first.
    const EAST: &str = "/adventure/player/at/x";
    const SOUTH: &str = "/adventure/player/at/z";
    for (key, path, direction) in [
        ("KeyS", SOUTH, 1),
        ("KeyD", EAST, 1),
        ("KeyA", EAST, -1),
        ("KeyW", SOUTH, -1),
    ] {
        let screen = client.settled()?;
        let start = screen.at(path).as_i64().context("missing hero position")?;
        hold(client, key, |s| {
            s.at(path)
                .as_i64()
                .is_some_and(|position| (position - start) * direction >= 6)
        })?;
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}

fn revisit(client: &mut Client) -> Result<()> {
    talk(client, 1, "Mira")?;
    let first = client.wait_until("first introduction", |s| {
        s.at("/adventure/player/met/0") == 1
            && s.at("/adventure/greeting").is_null()
            && legible(s, "Willkommen in Sonnenhain")
    })?;
    photograph(client, "begegnung")?;
    click(client, "close", 0)?;
    client.wait_until("back on the plaza", |s| visible(s, "journal", 0))?;
    talk(client, 1, "Mira")?;
    client.wait_until("Mira remembers this hero", |s| reunion(&first, s))?;
    photograph(client, "wiedersehen")?;
    click(client, "quest-detail", 0)?;
    click(client, "quests", 0)?;
    client.wait_until("bridge quest accepted", |s| {
        s.at("/adventure/player/active") == 1 && visible(s, "decks", 0)
    })?;
    Ok(())
}

fn reunion(first: &Screen, current: &Screen) -> bool {
    let conversation = "/adventure/conversation";
    current.at("/adventure/dialogue") == 1
        && current.at(conversation) != first.at(conversation)
        && current.at("/adventure/greeting") != first.at("/adventure/greeting")
        && current
            .at("/adventure/greeting")
            .as_str()
            .is_some_and(|line| {
                !line.trim().is_empty()
                    && !line.contains(ELF)
                    && !line.contains("Willkommen in Sonnenhain")
                    && legible(current, line)
            })
        && current.at("/adventure/player/met") == &json!([1])
}

// Realm catalogue keys are independent of the builder's display order.
const CARD_KEYS: usize = 215;
const COMMANDERS: [usize; 3] = [8, 21, 28];
const LLANOWAR: usize = 2;
const FYNDHORN: usize = 36;

fn expected_replacement(player: &Value) -> Option<Value> {
    let lists = player["decks"].as_array()?;
    if player["starter"] != 0 || lists.len() != COMMANDERS.len() {
        return None;
    }
    for (list, commander) in lists.iter().zip(COMMANDERS) {
        let counts = list.as_array()?;
        if counts.len() != CARD_KEYS
            || counts[commander] != 1
            || counts.iter().map(Value::as_u64).sum::<Option<u64>>()? != 40
        {
            return None;
        }
    }
    if lists[0][LLANOWAR] != 1 || lists[0][FYNDHORN] != 0 {
        return None;
    }
    // Compare every count after saving, including both untouched slots.
    let mut expected = player["decks"].clone();
    expected[0][LLANOWAR] = 0.into();
    expected[0][FYNDHORN] = 1.into();
    Some(expected)
}

fn edited_deck(player: &Value, expected: &Value) -> bool {
    player["starter"] == 0 && &player["decks"] == expected
}

const SEARCH: &str = "Build(FocusBuild(Search))";
const SAVE: &str = "Build(SaveDeck)";
const BACK: &str = "Build(CloseBuilder)";

fn starter_editor(screen: &Screen) -> bool {
    let editor = screen.at("/account/builder");
    editor["scoped"] == true
        && editor["commander_identity"] == "G"
        && editor["main"] == 40
        && editor["side"] == 0
        && editor["dirty"] == false
        && editor["saveable"] == true
        && editor["query"] == ""
        && editor["results"] == 37
        && screen.control(SEARCH).is_some()
        && screen.control(BACK).is_some()
}

fn search(client: &Client, query: &str, results: usize) -> Result<()> {
    client.click(press(SEARCH))?;
    client.wait_until("deck search has the caret", |s| {
        s.at("/account/builder/nav") == "Field"
    })?;
    client.type_text(query)?;
    client.wait_until(&format!("{results} results for {query}"), |s| {
        s.at("/account/builder/query") == query && s.at("/account/builder/results") == results
    })?;
    Ok(())
}

fn decks(client: &mut Client) -> Result<Value> {
    let before = client.screen()?;
    let expected = expected_replacement(before.at("/adventure/player"))
        .context("three 39-card starters with their fixed commanders")?;
    client.press("B")?;
    client.wait_until("Adventure's starter in the deck editor", starter_editor)?;

    // Unowned, outside green identity, and banned respectively.
    for excluded in ["Lightning Bolt", "Plains", "Heroic Intervention"] {
        search(client, excluded, 0)?;
        client.press("Escape")?;
        client.wait_until("the complete green collection", starter_editor)?;
    }
    search(client, "Llanowar Elves", 1)?;
    client.press("ArrowDown")?;
    client.wait_until("Llanowar Elves selected", |s| {
        s.at("/account/builder/nav") == "Pool(0)"
    })?;
    client.press("Minus")?;
    client.wait_until("incomplete list cannot be saved", |s| {
        s.at("/account/builder/main") == 39
            && s.flag("/account/builder/dirty")
            && s.at("/account/builder/saveable") == false
    })?;
    client.press("Escape")?;
    client.wait_until("clear the selected card search", |s| {
        s.at("/account/builder/query") == ""
    })?;
    search(client, "Fyndhorn Elves", 1)?;
    client.press("Enter")?;
    client.wait_until("replacement restores a legal 39 + 1 list", |s| {
        s.at("/account/builder/main") == 40
            && s.at("/account/builder/side") == 0
            && s.at("/account/builder/commander_identity") == "G"
            && s.flag("/account/builder/dirty")
            && s.flag("/account/builder/saveable")
            && s.control(SAVE).is_some()
    })?;
    client.press("Escape")?;
    client.wait_until("clear the card search", |s| {
        s.at("/account/builder/query") == ""
    })?;
    photograph(client, "deckbau")?;
    client.click(press(SAVE))?;
    client.wait_until("edited list confirmed by the realm", |s| {
        edited_deck(s.at("/adventure/player"), &expected)
            && s.at("/account/builder/dirty") == false
            && s.control(BACK).is_some()
    })?;
    client.click(press(BACK))?;
    let plaza = client.wait_until("Sivra returns to the plaza", |s| {
        !s.flag("/account/builder/scoped")
            && s.control(BACK).is_none()
            && s.at("/adventure/player/zone") == "Town"
            && s.at("/adventure/ground/origin").is_array()
            && legible(s, ELF)
            && visible(s, "deck-pick", 1)
    })?;
    for key in [
        "main",
        "side",
        "dirty",
        "query",
        "results",
        "commander_identity",
    ] {
        ensure!(
            before.at("/account/builder")[key] == plaza.at("/account/builder")[key],
            "Adventure changed the regular deck editor's {key}"
        );
    }
    click(client, "deck-pick", 1)?;
    client.wait_until("second deck from the bar", |s| {
        s.at("/adventure/player/starter") == 1 && s.at("/adventure/player/decks") == &expected
    })?;
    photograph(client, "deckleiste")?;
    client.press("Digit1")?;
    client.wait_until("first custom deck from the keyboard", |s| {
        edited_deck(s.at("/adventure/player"), &expected)
    })?;
    Ok(expected)
}

fn mantle(client: &mut Client) -> Result<()> {
    walk(client, -32, 18)?;
    talk(client, 3, "Fen")?;
    client.wait_until("Fen's shoulder stock", |s| {
        visible(s, "offers", 2) && legible(s, "Bernsteinmantel")
    })?;
    photograph(client, "haendler")?;
    click(client, "offers", 2)?;
    client.wait_until("mantle purchased for five gold", |s| {
        s.at("/adventure/player/inventory/0") == "Mantle" && s.at("/adventure/player/gold") == 7
    })?;
    click(client, "close", 0)?;
    click(client, "inventory", 0)?;
    click(client, "equipment", 3)?;
    client.wait_until("mantle worn on the shoulder slot", |s| {
        s.at("/adventure/player/equipped/0") == "Mantle" && legible(s, "Angelegt")
    })?;
    photograph(client, "bernsteinmantel")?;
    click(client, "close", 0)?;
    client.wait_until("back at the market", |s| visible(s, "journal", 0))?;
    photograph(client, "am-markt")
}

// At laptop widths the long diagonal legs would hit the minimap or
// chat. Each new region starts with the camera at its default zoom.
fn frame_route(client: &Client) -> Result<()> {
    if client.viewport().width < Viewport::FULL_HD.width {
        let window = client.settled()?.window();
        client.scroll(at(window.w * 0.5, window.h * 0.5), 7.)?;
    }
    Ok(())
}

fn dungeon(client: &mut Client) -> Result<()> {
    frame_route(client)?;
    // Click past the scout and the messenger's patrol. On the eastern
    // verge the messenger's nameplate can cover the trail.
    for (x, z) in [
        (0, 145),
        (4, 54),
        (9, 35),
        (9, -12),
        (-11, -43),
        (32, -100),
        (26, -149),
        (21, -192),
    ] {
        walk(client, x, z)?;
    }
    photograph(client, "waldtor")?;
    // Continue north beyond the interactive gate to the outer treeline.
    // These clicks stay in sight even at the default Full HD zoom.
    for (x, z) in [(0, -256), (0, -322), (0, -374), (21, -432)] {
        walk(client, x, z)?;
    }
    photograph(client, "waldgrenze")?;
    // W follows the camera. From the last waypoint it covers about
    // 19 dm west over the 43 dm north to the crossing at (0, -475).
    hold(client, "KeyW", |s| {
        s.at("/adventure/player/zone") == "Dungeon"
    })?;
    client.wait_for("vault entrance", Duration::from_secs(60), |s| {
        s.at("/adventure/player/zone") == "Dungeon" && !s.flag("/adventure/player/paused")
    })?;
    // Clear the arrival point before turning toward the first hall.
    walk(client, 0, 145)?;
    frame_route(client)?;
    photograph(client, "echogewoelbe")?;
    // The three stone partitions open on the left, right and centre.
    for (route, photo) in [
        (&[(-53, 165), (-80, 127), (-116, 115)][..], "esse"),
        (
            &[(-85, 74), (-28, 69), (29, 48), (86, 45), (120, 18)],
            "glasgang",
        ),
        (&[(92, -32), (86, -65)], "kantor"),
        (&[(42, -65), (0, -85), (0, -125), (0, -151)], "abendglocke"),
    ] {
        for &(x, z) in route {
            walk(client, x, z)?;
        }
        photograph(client, photo)?;
    }
    ui::inspect_enemy(client, 24, "Der Glockenhüter", "glockenhueter", false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_edit_the_regular_library_or_an_unexpected_pool() {
        let mut state = json!({
            "account": {"builder": {
                "scoped":true, "main":40, "side":0, "dirty":false, "query":"", "results":37,
                "commander_identity":"G", "saveable":true
            }},
            "lobby_controls":[{"press":SEARCH},{"press":BACK}]
        });
        let ready = |data: &Value| starter_editor(&Screen::new(data.clone(), (1920., 1080.)));
        assert!(ready(&state));
        for (field, value) in [
            ("scoped", false.into()),
            ("results", 36.into()),
            ("main", 39.into()),
            ("commander_identity", "W".into()),
            ("saveable", false.into()),
            ("dirty", true.into()),
            ("query", "Plains".into()),
        ] {
            let mut other = state.clone();
            other["account"]["builder"][field] = value;
            assert!(!ready(&other));
        }
        state["lobby_controls"] = json!([]);
        assert!(!ready(&state));
    }

    #[test]
    fn reunion_requires_a_new_visible_reply_without_the_character_name() {
        let screen = |number: u64, line: &str, hidden: bool| {
            Screen::new(
                json!({
                    "adventure": {
                        "conversation":number, "dialogue":1, "greeting":line,
                        "player":{"met":[1]}
                    },
                    "ui_nodes":[{"x":32,"y":70,"w":300,"h":30,"t":line,"hid":hidden}]
                }),
                (800., 600.),
            )
        };
        let first = screen(1, "Willkommen in Sonnenhain!", false);
        let reply = "Gerade an dich habe ich gedacht, Abenteurer.";
        assert!(!reunion(&first, &screen(1, reply, false)));
        assert!(!reunion(
            &first,
            &screen(2, "Willkommen in Sonnenhain!", false)
        ));
        assert!(!reunion(&first, &screen(2, "Hallo, Sivra!", false)));
        assert!(!reunion(&first, &screen(2, reply, true)));
        assert!(reunion(&first, &screen(2, reply, false)));
    }

    #[test]
    fn require_the_exact_replacement_and_the_active_slot() {
        let mut player = json!({"starter":0, "decks":[[],[],[]]});
        assert!(expected_replacement(&player).is_none());
        for (slot, (commander, basic)) in COMMANDERS.into_iter().zip([0, 13, 24]).enumerate() {
            let mut counts = vec![0_u8; CARD_KEYS];
            counts[commander] = 1;
            counts[basic] = 39;
            player["decks"][slot] = json!(counts);
        }
        player["decks"][0][0] = 38.into();
        player["decks"][0][LLANOWAR] = 1.into();
        let expected = expected_replacement(&player).unwrap();
        assert!(!edited_deck(&player, &expected));
        player["decks"][0][LLANOWAR] = 0.into();
        player["decks"][0][FYNDHORN] = 1.into();
        assert!(edited_deck(&player, &expected));
        player["starter"] = 1.into();
        assert!(!edited_deck(&player, &expected));
        player["starter"] = 0.into();
        player["decks"][1][COMMANDERS[1]] = 0.into();
        player["decks"][1][13] = 40.into();
        assert!(!edited_deck(&player, &expected));
    }
}
