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

pub(super) fn run(client: &mut Client) -> Result<()> {
    guest(client, "Liora").context("guest entry")?;
    create(client, ELF).context("first named hero")?;
    let original = client.screen()?.at("/adventure/player/appearance").clone();
    steer(client).context("keyboard steering")?;
    revisit(client).context("Mira's return greeting")?;
    decks(client).context("deck editor and bar")?;
    mantle(client).context("merchant and paper doll")?;
    to_forest(client).context("town gate")?;
    dungeon(client).context("expedition into the vault")?;
    return_to_hub(client)?;
    open_adventure(client)?;
    client.wait_until("saved elf on the roster", |s| {
        visible(s, "hero", 0) && legible(s, ELF)
    })?;
    ui::turn_preview(client)?;
    photograph(client, "heldenauswahl")?;
    click(client, "hero-new", 0)?;
    create(client, DWARF).context("second named hero")?;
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
            player["zone"] == "Dungeon"
                && player["appearance"] == original
                && player["equipped"][0] == "Mantle"
                && player["met"][0] == 1
                && edited_deck(player)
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
            json!({"people":"Elf","gender":"Feminine","face":3,"physique":1}),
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
            && player["starter"] == 0
            && player["gold"] == 12
            && player["met"] == json!([])
            && player["equipped"] == json!([])
            && player["inventory"] == json!([])
            && player["decks"] == json!([[], [], []]),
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

// The first slot starts with 60 green cards. Plains is catalogue key 13,
// irrespective of the builder's search order or display language.
fn edited_deck(player: &Value) -> bool {
    player["starter"] == 0
        && player["decks"][0].as_array().is_some_and(|list| {
            list.get(13).is_some_and(|n| n == 1)
                && list.iter().map(Value::as_u64).sum::<Option<u64>>() == Some(61)
        })
}

const SEARCH: &str = "Build(FocusBuild(Search))";
const SAVE: &str = "Build(SaveDeck)";
const BACK: &str = "Build(CloseBuilder)";

fn starter_editor(screen: &Screen) -> bool {
    let editor = screen.at("/account/builder");
    editor["scoped"] == true
        && editor["main"] == 60
        && editor["side"] == 0
        && editor["dirty"] == false
        && editor["query"] == ""
        && editor["results"] == 35
        && screen.control(SEARCH).is_some()
        && screen.control(BACK).is_some()
}

fn decks(client: &mut Client) -> Result<()> {
    let before = client.screen()?;
    client.press("B")?;
    client.wait_until("Adventure's starter in the deck editor", starter_editor)?;

    // Both names are searchable in a regular library. Only Plains belongs
    // to the three starter lists this character can draw from.
    client.click(press(SEARCH))?;
    client.wait_until("deck search has the caret", |s| {
        s.at("/account/builder/nav") == "Field"
    })?;
    client.type_text("Lightning Bolt")?;
    client.wait_until("unowned card excluded from the pool", |s| {
        s.at("/account/builder/query") == "Lightning Bolt" && s.at("/account/builder/results") == 0
    })?;
    client.press("Escape")?;
    client.wait_until("the complete starter collection", starter_editor)?;
    client.click(press(SEARCH))?;
    client.wait_until("deck search is active after clearing", |s| {
        s.at("/account/builder/nav") == "Field"
    })?;
    client.type_text("Plains")?;
    client.wait_until("one matching basic land", |s| {
        s.at("/account/builder/query") == "Plains" && s.at("/account/builder/results") == 1
    })?;
    client.press("Enter")?;
    client.wait_until("saveable 61-card list", |s| {
        s.at("/account/builder/main") == 61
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
        edited_deck(s.at("/adventure/player"))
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
    for key in ["main", "side", "dirty", "query", "results"] {
        ensure!(
            before.at("/account/builder")[key] == plaza.at("/account/builder")[key],
            "Adventure changed the regular deck editor's {key}"
        );
    }
    click(client, "deck-pick", 1)?;
    client.wait_until("second deck from the bar", |s| {
        s.at("/adventure/player/starter") == 1
    })?;
    photograph(client, "deckleiste")?;
    client.press("Digit1")?;
    client.wait_until("first custom deck from the keyboard", |s| {
        edited_deck(s.at("/adventure/player"))
    })?;
    Ok(())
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

fn dungeon(client: &mut Client) -> Result<()> {
    // Stay clear of patrols when clicking through the forest.
    for (x, z) in [
        (0, 145),
        (32, 90),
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
    // The arch catches clicks beyond its raised silhouette. Walk to its
    // centre and hold W through the crossing until the handoff arrives.
    walk(client, 0, -210)?;
    hold(client, "KeyW", |s| {
        s.at("/adventure/player/zone") == "Dungeon"
    })?;
    client.wait_for("vault entrance", Duration::from_secs(60), |s| {
        s.at("/adventure/player/zone") == "Dungeon" && !s.flag("/adventure/player/paused")
    })?;
    // Clear the tall arrival arch before turning toward the first hall.
    walk(client, 0, 145)?;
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
                "scoped":true, "main":60, "side":0, "dirty":false, "query":"", "results":35
            }},
            "lobby_controls":[{"press":SEARCH},{"press":BACK}]
        });
        let ready = |data: &Value| starter_editor(&Screen::new(data.clone(), (1920., 1080.)));
        assert!(ready(&state));
        for (field, value) in [
            ("scoped", false.into()),
            ("results", 36.into()),
            ("main", 61.into()),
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
    fn require_the_added_card_and_the_active_slot() {
        let mut player = json!({"starter":0, "decks":[[],[],[]]});
        assert!(!edited_deck(&player));
        let mut counts = vec![0_u8; 35];
        counts[0] = 60;
        counts[13] = 1;
        player["decks"][0] = json!(counts);
        assert!(edited_deck(&player));
        player["starter"] = 1.into();
        assert!(!edited_deck(&player));
        player["starter"] = 0.into();
        player["decks"][0][0] = 59.into();
        assert!(!edited_deck(&player));
        player["decks"][0][0] = 61.into();
        player["decks"][0][13] = 0.into();
        assert!(!edited_deck(&player));
    }
}
