//! Whole games against the house, from the opening hand to the result and
//! back to the lobby, played with keys alone (`player`).
//!
//! Each one adds what a person does to a client in an evening: resizes it,
//! closes and reopens it, plays it in another language, fills the table.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::time::Duration;

/// Room for one game in a debug client.
const GAME: Duration = Duration::from_secs(420);

/// One of each, for a singleton deck of a hundred with 24 basic lands.
const SINGLETONS: &str = "Aang's Defense;\
    Abundant Countryside;\
    Adarkar Wastes;\
    Agent of Atlas;\
    An Offer You Can't Refuse;\
    Ancestral Vision;\
    Apothecary Initiate;\
    Arcane Denial;\
    Arrest;\
    Auspicious Ancestor;\
    Baldur's Gate;\
    Bishop of Wings;\
    Blessed Spirits;\
    Bygone Bishop;\
    Censor;\
    City of Brass;\
    Dawnhart Geist;\
    Deeproot Waters;\
    Disrupt;\
    Doomed Traveler;\
    Dragon Bell Monk;\
    Dreamcatcher;\
    Drowner Initiate;\
    Efficient Construction;\
    Elementalist Adept;\
    Elusive Spellfist;\
    Etherium Spinner;\
    Evermind;\
    Gallifrey Council Chamber;\
    Glimmervoid;\
    God-Pharaoh's Faithful;\
    Guardian of Solitude;\
    Hada Freeblade;\
    Hengegate Pathway;\
    Hesitation;\
    Holdout Settlement;\
    Hunted Witness;\
    Icatian Moneychanger;\
    Inexorable Tide;\
    Jeskai Sage;\
    Jeskai Student;\
    Jhessian Thief;\
    Kiri-Onna;\
    Kjeldoran Javelineer;\
    Kor Firewalker;\
    Lunar Mystic;\
    Mana Confluence;\
    Mesa Enchantress;\
    Mistfire Adept;\
    Monastery Mentor;\
    Murmuring Mystic;\
    Myrsmith;\
    Mystic Remora;\
    Novice Inspector;\
    Plaza of Heroes;\
    Pure Reflection;\
    Quest for the Holy Relic;\
    Rasputin Dreamweaver;\
    Seeker of the Way;\
    Shipwreck Dowser;\
    Springjack Pasture;\
    Squelch;\
    Stormkeld Prowler;\
    Storyteller Pixie;\
    Stymied Hopes;\
    TVA Bureaucrat;\
    Tendo Ice Bridge;\
    The Mechanist, Aerial Artisan;\
    Thraben Inspector;\
    Thran Quarry;\
    Three Steps Ahead;\
    Twisted Image;\
    Umara Entangler;\
    Unknown Shores;\
    Venerable Knight;\
    Worthy Knight";

/// From the result sheet back to a lobby that can start the next game. By
/// the controls' own names, so it works in every language.
fn back_to_the_lobby(client: &mut Client) -> Result<()> {
    client.wait_until("the result", |s| s.control("End(Leave)").is_some())?;
    // The verdict settles over the last blow for a moment after its controls
    // are there, and a press before it has is not taken.
    std::thread::sleep(Duration::from_secs(4));
    client.settled()?;
    client.screenshot("result")?;
    client.click(press("End(Leave)"))?;
    client.wait_until("the offline lobby again", |s| {
        s.at_rest()
            && s.at("/phase") == "Closed"
            && s.control("Play(PlayHouse)").is_some()
            && s.control("End(Leave)").is_none()
    })?;
    client.settled()?;
    client.screenshot("lobby-after")?;
    Ok(())
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn whole_duel_from_the_keyboard() {
    let launch = Launch::new().env("BAYLEE_DEV_SEED", "4242");
    e2e::run_with(launch, |client| {
        client.play_the_house()?;
        let played = client.play_to_the_end(GAME, |_, _| Ok(()))?;
        eprintln!("{played:?}");
        back_to_the_lobby(client)
    });
}

/// Four chairs, in German, and a window that is never left alone. Its player
/// skips turns of the others, and may be out long before the game ends. From
/// six life: from 20 a debug house was still at it after 500 seconds.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn whole_commander_table_of_four_while_the_window_changes() {
    let launch = Launch::new()
        .lang("de")
        .env("BAYLEE_DEV_SEED", "97")
        .env("BAYLEE_DEV_SEAT_LIFE", "0:6;1:6;2:6;3:6")
        .env(
            "BAYLEE_DEV_DECKS",
            "ring-lyra;ring-ryusei;ring-tatyova;ring-sheoldred",
        );
    e2e::run_with(launch, |client| {
        client.play_local_table_from(4, Some(20))?;
        let mut asked = 0_usize;
        let played = client.play_to_the_end(Duration::from_secs(500), |client, screen| {
            asked += 1;
            if asked.is_multiple_of(25) {
                let sizes = Viewport::ALL;
                let size = sizes[(asked / 25) % sizes.len()];
                client.resize(size)?;
                client.screenshot(&format!("turn-{}-{}", screen.at("/view/turn"), size.name))?;
            }
            Ok(())
        })?;
        eprintln!("{played:?}");
        client.resize(Viewport::FULL_HD)?;
        back_to_the_lobby(client)
    });
}

/// A singleton deck saved in one run of the client and played, in Japanese,
/// in the next.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn whole_highlander_duel_with_a_deck_from_the_last_run() {
    let launch = Launch::new().lang("ja").env("BAYLEE_DEV_SEED", "311");
    e2e::run_with(launch.clone(), |client| {
        let mut cards: Vec<String> = SINGLETONS.split(';').map(|c| format!("1 {c}")).collect();
        cards.push("11 Island".into());
        cards.push("13 Plains".into());
        let decks = json!({ "decks": [{
            "id": "019b46f0-0000-7000-8000-000000000001",
            "name": "Ein sehr langer Deckname, der in keiner Zeile ganz Platz hat 長い名前のデッキ",
            "cards": cards,
            "format": "highlander",
        }]});
        let file = client.dir().join("config/baylee/offline-decks.json");
        std::fs::write(&file, decks.to_string())?;
        client.restart(&launch)?;
        client.play_the_house()?;
        client.screenshot("opening-hand")?;
        let played = client.play_to_the_end(GAME, |_, _| Ok(()))?;
        eprintln!("{played:?}");
        back_to_the_lobby(client)
    });
}

/// Forty tokens, a hand of twenty and long names, on the smallest desktop.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn whole_duel_on_a_crowded_table() {
    let mut board = vec!["0:Okina, Temple to the Grandfathers"; 1];
    board.extend(["0:Plains"; 8]);
    board.extend(["0:Island"; 4]);
    board.extend(["1:Memnite"; 12]);
    board.extend(["0:Ornithopter"; 14]);
    board.extend(["0:Darksteel Myr"; 14]);
    let mut hand = vec!["0:Counterspell"; 4];
    hand.extend(["0:Plains"; 10]);
    hand.extend(["0:Serra Angel"; 6]);
    let launch = Launch::new()
        .viewport(Viewport::DESKTOP_FLOOR)
        .env("BAYLEE_DEV_SEED", "5150")
        .env("BAYLEE_DEV_SEAT_BOARD", &board.join(";"))
        .env("BAYLEE_DEV_SEAT_HAND", &hand.join(";"));
    e2e::run_with(launch, |client| {
        client.play_the_house()?;
        client.screenshot("dealt")?;
        let played = client.play_to_the_end(GAME, |_, _| Ok(()))?;
        eprintln!("{played:?}");
        back_to_the_lobby(client)
    });
}

/// Three hundred permanents on each side (#556: a client that could not hold
/// such a table lost its connection over it again and again). What counts is
/// that the table still answers: a key moves something within a second.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_huge_board_still_answers() {
    let mut board = Vec::new();
    for card in SINGLETONS.split(';').take(50) {
        for seat in 0..2 {
            board.extend((0..6).map(|_| format!("{seat}:{card}")));
        }
    }
    let launch = Launch::new()
        .env("BAYLEE_DEV_SEED", "5150")
        .env("BAYLEE_DEV_SEAT_BOARD", &board.join(";"));
    e2e::run_with(launch, |client| {
        client.play_the_house()?;
        client.press("K")?;
        client.wait_until("the first turn", |s| {
            s.in_duel() && s.control("Keep").is_none() && !s.at("/interaction/pending").is_null()
        })?;
        client.screenshot("huge")?;
        client.devctl().post("perf", &json!({"reset": true}))?;
        let mut slowest = Duration::ZERO;
        for key in ["D", "D", "D", "S", "D", "W", "D"] {
            let before = client.screen()?.hovered();
            let pressed = std::time::Instant::now();
            client.press(key)?;
            client.wait_until("the cursor moves", |s| s.hovered() != before)?;
            slowest = slowest.max(pressed.elapsed());
        }
        let perf = client.devctl().post("perf", &json!({"reset": false}))?;
        eprintln!("slowest key {slowest:?}, frames {perf}");
        ensure!(slowest < Duration::from_secs(1), "a key took {slowest:?}");
        Ok(())
    });
}
