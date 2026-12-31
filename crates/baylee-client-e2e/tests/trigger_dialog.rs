//! The dialog in which a player sorts their own triggers
//! (`docs/client/triggers.md` §"The order of a player's own triggers"),
//! photographed in every state it can be in, for whoever judges its look.
//!
//! What a board asks is set up by cards that all watch the same thing: a
//! creature that enters, or a land.
use std::time::Duration;

use anyhow::Context;
use baylee_client_e2e::Clip;
use baylee_client_e2e::prelude::*;

/// From a phone's window to 4K.
const SIZES: [Viewport; 4] = [
    Viewport::PHONE,
    Viewport::new("desk", 1280, 800),
    Viewport::FULL_HD,
    Viewport::UHD,
];

const LONG: Duration = Duration::from_secs(180);
/// A control only an open sheet has, whatever it asks.
const OPEN: &str = "Counts";
const FOLD: &str = "Fold";

/// Three free creatures and nothing to pay for.
const FREE: &str = "0:Ornithopter;0:Ornithopter;0:Ornithopter;0:Plains";

/// `times` copies of each of these for the player.
fn board(cards: &[(&str, usize)]) -> String {
    let mut all = vec!["0:Plains".to_owned()];
    for (card, times) in cards {
        all.extend(std::iter::repeat_n(format!("0:{card}"), *times));
    }
    all.join(";")
}

fn launch(cards: &[(&str, usize)], hand: &str) -> Launch {
    Launch::new()
        .lang("de")
        .viewport(Viewport::FULL_HD)
        .preference("reduce_motion", true.into())
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", &board(cards))
        .env("BAYLEE_DEV_SEAT_HAND", hand)
}

fn point_at_nothing(client: &Client) -> Result<()> {
    // After a resize the pointer can already be in this corner. Only
    // real motion takes the highlight back from the keyboard.
    client.hover(at(32.0, 3.0))?;
    client.hover(at(3.0, 3.0))?;
    client.wait_until("no tooltip and no card", |s| {
        s.at_rest() && s.hovered().is_none() && s.at("/tooltip").is_null()
    })?;
    Ok(())
}

/// No word of the sheet, or of the bar it folds to, is written over another
/// or past the edge.
fn nothing_is_written_over(screen: &Screen) -> Result<()> {
    let nodes = screen.nodes();
    let Some(fold) = screen.control(FOLD).map(|fold| fold.rect) else {
        return Ok(());
    };
    // Its mark, and from there up to what is not as wide as the window.
    let mark = (0..nodes.len()).find(|at| {
        let (x, y) = nodes[*at].rect.centre();
        !nodes[*at].hidden && nodes[*at].text.is_some() && fold.holds(x, y)
    });
    let mut panel = mark.context("the fold key has no mark")?;
    while let Some(over) = nodes[panel].parent
        && nodes[over].rect.w < screen.window().w - 1.0
    {
        panel = over;
    }
    let words: Vec<(&str, Rect)> = (0..nodes.len())
        .filter(|at| !nodes[*at].hidden && screen.is_within(*at, panel))
        .filter(|at| !screen.scrolled_away(*at))
        .filter_map(|at| Some((nodes[at].text.as_deref()?, nodes[at].rect)))
        .filter(|(words, _)| !words.trim().is_empty())
        .collect();
    ensure!(words.len() > 3, "the sheet has {} words", words.len());
    for (at, (one, rect)) in words.iter().enumerate() {
        ensure!(
            nodes[panel].rect.contains(rect, 1.0),
            "{one:?} at {rect} leaves the sheet at {}",
            nodes[panel].rect
        );
        for (other, over) in &words[at + 1..] {
            let both = rect.overlap(over);
            ensure!(
                both.w <= 1.0 || both.h <= 2.0,
                "{one:?} at {rect} is written over {other:?} at {over}"
            );
        }
    }
    Ok(())
}

fn picture(client: &mut Client, name: &str) -> Result<()> {
    point_at_nothing(client)?;
    let name = format!("{name}-{}", client.viewport().name);
    client.screenshot(&name)?;
    nothing_is_written_over(&client.settled()?).context(name)
}

fn at_every_size(client: &mut Client, name: &str) -> Result<()> {
    for size in SIZES {
        client.resize(size)?;
        picture(client, name)?;
    }
    client.resize(Viewport::FULL_HD)?;
    Ok(())
}

/// Into the player's own first main phase, from the opening hand.
fn to_my_main_phase(client: &Client) -> Result<()> {
    client.press("K")?;
    to_my_main_phase_after(client, None)
}

/// Into the first main phase of the player's own after this turn, passing
/// at every stop on the way.
fn to_my_main_phase_after(client: &Client, turn: Option<u64>) -> Result<()> {
    for _ in 0..80 {
        let screen = client.wait_for("a stop of this seat's", LONG, |s| {
            s.at_rest() && s.at("/view/awaiting") == s.at("/view/seat")
        })?;
        if screen.at("/view/active") == screen.at("/view/seat")
            && screen.at("/view/step") == "Main"
            && screen.at("/view/turn").as_u64() > turn
        {
            return Ok(());
        }
        let seq = screen.at("/view/seq").as_u64();
        // At a full table the next stop may already be on its way, and a
        // press meant for this one would pass that one by.
        std::thread::sleep(Duration::from_millis(400));
        if client.screen()?.at("/view/seq").as_u64() != seq {
            continue;
        }
        // Nobody attacks and nobody blocks here.
        let fights = ["ChooseAttackers", "ChooseBlockers"]
            .iter()
            .any(|asks| !screen.at(&format!("/interaction/pending/{asks}")).is_null());
        client.press(if fights { "O" } else { "Space" })?;
        client.wait_for("the game moving on", LONG, |s| {
            s.at("/view/seq").as_u64() != seq
        })?;
    }
    bail!("the player's own main phase never came")
}

fn a_duel(client: &Client) -> Result<()> {
    client.play_offline()?;
    client.click(press("Play(PlayHouse)"))?;
    client.wait_for("the opening hand", LONG, |s| {
        s.in_duel() && s.at_rest() && s.control("Keep").is_some()
    })?;
    to_my_main_phase(client)
}

fn a_table_of(client: &Client, players: usize) -> Result<()> {
    client.play_offline()?;
    client.click(press("Play(CreateTable)"))?;
    client.click(press(format!("Play(Players({players}))")))?;
    client.click(press("Play(Open)"))?;
    let last = format!("Room(Inspect({}))", players - 1);
    client.wait_until("every chair", |s| s.control(&last).is_some())?;
    client.click(press("Room(StartRoom(0))"))?;
    client.wait_for("the opening hand", LONG, |s| {
        s.in_duel() && s.at_rest() && s.control("Keep").is_some()
    })?;
    to_my_main_phase(client)
}

/// [`play`] with a finger on a phone: the hand peeks, so the first tap on the
/// card's head opens it, the second chooses the card and the third plays it.
fn play_by_finger(client: &Client, card: &str) -> Result<()> {
    let drawn = |screen: &Screen| {
        let mut held = screen.cards_in("hand").filter(|c| c.name == card);
        held.next().map(|c| c.rect)
    };
    let tap = |what: &str, holds: &dyn Fn(&Screen) -> bool| {
        let rect = drawn(&client.settled()?).with_context(|| format!("{card} in the hand"))?;
        client.tap(at(rect.centre().0, rect.y + 12.0))?;
        client.wait_until(what, holds).map(|_| ())
    };
    client.wait_for("a quiet main phase", LONG, |s| {
        s.at_rest()
            && s.at("/view/awaiting") == s.at("/view/seat")
            && s.at("/interaction/pending")
                .to_string()
                .contains("Priority")
            && s.at("/view/stack").as_array().is_some_and(Vec::is_empty)
    })?;
    client.open_phone_hand(card)?;
    tap("the card is chosen", &|s| !s.at("/armed").is_null())?;
    tap("it is on the stack", &|s| {
        let stack = s.at("/view/stack").as_array();
        stack.is_some_and(|x| !x.is_empty())
    })?;
    client.press("Space")
}

/// Plays `card`, which sets everything on the board off.
fn play(client: &Client, card: &str) -> Result<()> {
    let screen = client.wait_for("a quiet main phase", LONG, |s| {
        s.at_rest()
            && s.at("/view/awaiting") == s.at("/view/seat")
            && s.at("/interaction/pending")
                .to_string()
                .contains("Priority")
            && s.at("/view/stack").as_array().is_some_and(Vec::is_empty)
    })?;
    let (x, y) = screen
        .cards_in("hand")
        .find(|c| c.name == card)
        .with_context(|| format!("{card} in the hand"))?
        .rect
        .centre();
    client.click(at(x, y))?;
    if card != "Plains" {
        let armed = |s: &Screen| !s.at("/armed").is_null();
        if client.wait_until("it is armed", armed).is_err() {
            // On a machine busy with several clients a hand still moving can
            // take the card from under the pointer.
            client.click(at(x, y))?;
            client.wait_until("it is armed", armed)?;
        }
        client.press("Space")?;
        client.wait_for("it is on the stack", LONG, |s| {
            s.at("/view/stack")
                .as_array()
                .is_some_and(|x| !x.is_empty())
        })?;
        client.press("Space")?;
    }
    Ok(())
}

/// Plays it and waits for the sheet.
fn ask(client: &Client, card: &str) -> Result<()> {
    play(client, card)?;
    client.wait_for("the sheet", LONG, |s| {
        s.at_rest() && s.control(OPEN).is_some()
    })?;
    Ok(())
}

/// Sends the order and passes until the stack is empty again.
fn send_and_resolve(client: &Client) -> Result<()> {
    client.press("Enter")?;
    client.wait_for("the triggers on the stack", LONG, |s| {
        s.at_rest()
            && s.control(OPEN).is_none()
            && s.at("/view/stack").as_array().is_some_and(|x| x.len() > 1)
    })?;
    resolve(client)
}

/// Passes until the stack is empty again.
fn resolve(client: &Client) -> Result<()> {
    for _ in 0..80 {
        let screen = client.wait_for("a stop", LONG, |s| {
            s.at_rest() && s.at("/view/awaiting") == s.at("/view/seat")
        })?;
        if screen
            .at("/view/stack")
            .as_array()
            .is_some_and(Vec::is_empty)
        {
            return Ok(());
        }
        let seq = screen.at("/view/seq").as_u64();
        client.press("Space")?;
        client.wait_for("the next one", LONG, |s| s.at("/view/seq").as_u64() != seq)?;
    }
    bail!("the stack never emptied")
}

const TWO: [(&str, usize); 2] = [("Soul Warden", 1), ("Impact Tremors", 1)];

/// Takes the row of `card` up and puts it at `place`, by the keys alone.
fn put(client: &Client, card: &str, place: usize) -> Result<()> {
    let at = rows(&client.settled()?)
        .iter()
        .position(|row| row.card == card)
        .with_context(|| format!("a row of {card}"))?;
    client.press((at + 1).to_string().as_str())?;
    client.press("Space")?;
    client.press(place.to_string().as_str())?;
    client.press("Space")?;
    let after = rows(&client.settled()?);
    ensure!(after[place - 1].card == card, "{card} is not at {place}");
    Ok(())
}

/// Two different triggers, folded to the bar, its counts, a rule laid down
/// and the note of its answer, and the list that holds it.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn two_of_them_and_a_rule() {
    e2e::run_with(launch(&TWO, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "two")?;
        client.click(press(FOLD))?;
        client.wait_until("the bar", |s| s.control(OPEN).is_none())?;
        at_every_size(client, "folded")?;
        client.press("X")?;
        client.wait_until("the sheet again", |s| s.control(OPEN).is_some())?;
        send_and_resolve(client)?;

        ask(client, "Ornithopter")?;
        client.press("I")?;
        at_every_size(client, "counts")?;
        client.press("I")?;
        client.click(press("Keys"))?;
        at_every_size(client, "keys")?;
        client.click(press("Keys"))?;
        client.click(press("Reach(Game)"))?;
        client.settled()?;
        at_every_size(client, "rule")?;
        send_and_resolve(client)?;

        play(client, "Ornithopter")?;
        client.wait_for("the rule's answer on the stack", LONG, |s| {
            s.at_rest() && s.at("/view/stack").as_array().is_some_and(|x| x.len() == 2)
        })?;
        ensure!(client.screen()?.control(OPEN).is_none(), "it asked");
        client.screenshot("note-full-hd")?;
        client.click(press("Remembered"))?;
        client.settled()?;
        at_every_size(client, "remembered")?;
        client.click(text("Zurück"))?;
        client.click(text("Einstellungen"))?;
        client.click(press("Settings(Section(Gameplay))"))?;
        client.hover(press("Settings(ToggleTriggerNote)"))?;
        client.settled()?;
        client.screenshot("settings-full-hd")?;
        Ok(())
    });
}

/// The last minute, on the sheet and on its bar. What happens once it is over
/// is `time_runs_out_on_what_is_shown`'s.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn the_last_minute() {
    e2e::run_with(launch(&TWO, FREE).env("BAYLEE_DEV_CLOCK", "42"), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "clock")?;
        client.click(press(FOLD))?;
        client.wait_until("the bar", |s| s.control(OPEN).is_none())?;
        at_every_size(client, "clock-folded")
    });
}

/// The same with an order that may lose, and which the player would lose by
/// as the triggers came, too: two lines beside the clock, on the sheet and on
/// its bar.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn the_last_minute_of_an_order_that_may_lose() {
    let cards = [("Swamp", 1), ("Soul Warden", 1), ("Soul's Attendant", 1)];
    let launch = launch(&cards, "0:Maggot Carrier;0:Plains")
        .env("BAYLEE_DEV_SEAT_LIFE", "0:1;1:20")
        .env("BAYLEE_DEV_CLOCK", "55");
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Maggot Carrier")?;
        put(client, "Maggot Carrier", 1)?;
        client.wait_until("the last minute", |s| s.shows("dann wie sie kamen:"))?;
        client.settled()?.expect_shows("du kannst verlieren")?;
        at_every_size(client, "clock-loses")?;
        client.click(press(FOLD))?;
        client.wait_until("the bar", |s| s.control(OPEN).is_none())?;
        at_every_size(client, "clock-loses-folded")?;
        // And in the narrowest window, where the bar has the least room.
        client.resize(Viewport::COMPACT)?;
        picture(client, "clock-loses-folded")
    });
}

/// The cards on the stack, the first to resolve first.
fn on_the_stack(screen: &Screen) -> Vec<String> {
    let stack = screen.at("/view/stack");
    let items = stack.as_array().into_iter().flatten().rev();
    items
        .filter_map(|item| item["name"].as_str())
        .map(str::to_owned)
        .collect()
}

/// The cards of the rows, from the top.
fn on_the_sheet(screen: &Screen) -> Vec<String> {
    rows(screen).into_iter().map(|row| row.card).collect()
}

/// Nobody presses anything: the order on show goes just before zero, though
/// it is not the suggestion. The next order on show loses: the sheet says
/// that they will go as they came, and sends nothing itself. What a table
/// does at zero is the host's; the local one lets the question stand.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn time_runs_out_on_what_is_shown() {
    let cards = [
        ("Ankh of Mishra", 1),
        ("Tunneling Geopede", 1),
        ("Exploration", 1),
    ];
    let launch = launch(&cards, "0:Plains;0:Plains;0:Plains")
        .env("BAYLEE_DEV_CLOCK", "30")
        .env("BAYLEE_DEV_SEAT_LIFE", "0:4;1:2");
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        for (says, name) in [
            ("dann diese Reihenfolge", "zero-shown"),
            ("dann wie sie kamen", "zero-offered"),
        ] {
            ask(client, "Plains")?;
            client.press("R")?;
            let screen = client.settled()?;
            let shown = on_the_sheet(&screen);
            ensure!(shown[0] == "Ankh of Mishra", "{shown:?}");
            screen.expect_shows(says)?;
            picture(client, name)?;
            if name == "zero-offered" {
                client.steady_control(FOLD)?;
                client.click(press(FOLD))?;
                client.wait_until("the bar", |s| {
                    s.flag("/browser/put_aside")
                        && s.control(OPEN).is_none()
                        && s.control(FOLD).is_some()
                })?;
                picture(client, "zero-offered-folded")?;
                client.press("Escape")?;
                client.wait_until("the sheet open again", |s| {
                    !s.flag("/browser/put_aside") && s.control(OPEN).is_some()
                })?;
                let screen =
                    client.wait_for("time up with the order still on show", LONG, |s| {
                        s.shows("0:00") && s.control(OPEN).is_some()
                    })?;
                ensure!(on_the_sheet(&screen) == shown, "it was sent");
                return Ok(());
            }
            let screen = client.wait_for("the time running out", LONG, |s| {
                s.control(OPEN).is_none() && on_the_stack(s).len() == 2
            })?;
            let went = on_the_stack(&screen);
            ensure!(went == shown, "{went:?} went, not {shown:?}");
            resolve(client)?;
        }
        Ok(())
    });
}

/// The same two copies with something between them: no rule repeats that,
/// and the reach says so.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn an_order_no_rule_can_keep() {
    let cards = [("Soul Warden", 2), ("Impact Tremors", 1)];
    e2e::run_with(launch(&cards, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        let (x, _) = client.locate(&press("Reach(Always)"))?.centre();
        // The copies apart, and the other card between them.
        client.click(press_prefix("Split("))?;
        put(client, "Impact Tremors", 2)?;
        // It is no control any more, and stands beside the ones that are.
        let screen = client.settled()?;
        ensure!(
            screen.control("Reach(Always)").is_none(),
            "it can be chosen"
        );
        let (_, y) = screen.locate(&press("Reach(Suggest)"))?.centre();
        client.hover(at(x, y))?;
        client.wait_until("why not", |s| !s.at("/tooltip").is_null())?;
        client.screenshot("no-rule-full-hd")?;
        Ok(())
    });
}

/// A rule that was right with four life and would lose with two: it answers
/// nothing, and the sheet says why it asks.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_rule_that_would_lose() {
    let cards = [
        ("Ankh of Mishra", 1),
        ("Tunneling Geopede", 1),
        ("Exploration", 1),
    ];
    let launch =
        launch(&cards, "0:Plains;0:Plains;0:Plains").env("BAYLEE_DEV_SEAT_LIFE", "0:4;1:2");
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Plains")?;
        put(client, "Ankh of Mishra", 1)?;
        client.click(press("Reach(Game)"))?;
        client.wait_until("the rule on the button", |s| {
            s.shows("Bestätigen · Ganze Partie")
        })?;
        send_and_resolve(client)?;
        // It asks, says why, and shows the order that wins.
        ask(client, "Plains")?;
        let screen = client.settled()?;
        ensure!(
            screen.shows("Deine Regel würde hier einen Sieg verpassen"),
            "there is no word of the rule"
        );
        let shown = on_the_sheet(&screen);
        ensure!(shown[0] == "Tunneling Geopede", "{shown:?}");
        at_every_size(client, "held")
    });
}

/// A rule that nobody can say loses: at one life the Carrier ends the game
/// unless the Attendant is asked first and accepted. It answers with two life
/// left, and asks with one.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_rule_that_might_lose() {
    let cards = [("Swamp", 3), ("Soul's Attendant", 1)];
    let hand = "0:Maggot Carrier;0:Maggot Carrier;0:Maggot Carrier";
    let launch = launch(&cards, hand).env("BAYLEE_DEV_SEAT_LIFE", "0:3;1:20");
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Maggot Carrier")?;
        put(client, "Maggot Carrier", 1)?;
        client.click(press("Reach(Game)"))?;
        client.settled()?;
        client.press("Enter")?;
        decline_the_life(client)?;
        play(client, "Maggot Carrier")?;
        let screen = client.wait_for("the rule's answer on the stack", LONG, |s| {
            s.at_rest() && on_the_stack(s).len() == 2
        })?;
        ensure!(
            screen.control(OPEN).is_none(),
            "it asked with two life left"
        );
        ensure!(
            on_the_stack(&screen)[0] == "Maggot Carrier",
            "another order"
        );
        decline_the_life(client)?;
        ask(client, "Maggot Carrier")?;
        let screen = client.settled()?;
        ensure!(
            screen.shows("Deine Regel könnte dich hier die Partie kosten"),
            "there is no word of the rule"
        );
        at_every_size(client, "might-lose")
    });
}

/// Passes until the stack is empty, and says no to the life on the way.
fn decline_the_life(client: &Client) -> Result<()> {
    client.wait_for("the triggers on the stack", LONG, |s| {
        s.at_rest() && on_the_stack(s).len() == 2
    })?;
    for _ in 0..20 {
        let screen = client.wait_for("a stop", LONG, |s| {
            s.at_rest() && s.at("/view/awaiting") == s.at("/view/seat")
        })?;
        let asks = !screen.at("/interaction/pending/YesNo").is_null();
        if !asks && on_the_stack(&screen).is_empty() {
            return Ok(());
        }
        let seq = screen.at("/view/seq").as_u64();
        if asks {
            client.click(text("Nein"))?;
        } else {
            client.press("Space")?;
        }
        client.wait_for("the next one", LONG, |s| s.at("/view/seq").as_u64() != seq)?;
    }
    bail!("the stack never emptied")
}

/// Two rules answer in one turn, one for the game and one for always.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn two_rules_and_one_note() {
    let cards = [
        ("Soul Warden", 1),
        ("Impact Tremors", 1),
        ("Ankh of Mishra", 1),
        ("Tunneling Geopede", 1),
        ("Exploration", 1),
    ];
    let hand = "0:Ornithopter;0:Ornithopter;0:Plains;0:Plains";
    e2e::run_with(launch(&cards, hand), |client| {
        a_duel(client)?;
        for (card, reach) in [("Ornithopter", "Reach(Game)"), ("Plains", "Reach(Always)")] {
            ask(client, card)?;
            client.click(press(reach))?;
            client.settled()?;
            send_and_resolve(client)?;
        }
        for card in ["Ornithopter", "Plains"] {
            play(client, card)?;
            client.wait_for("the rule's answer on the stack", LONG, |s| {
                s.at_rest() && s.at("/view/stack").as_array().is_some_and(|x| x.len() == 2)
            })?;
            if card == "Ornithopter" {
                for _ in 0..2 {
                    client.press("Space")?;
                    client.settled()?;
                }
            }
        }
        client.screenshot("two-rules-full-hd")?;
        client.click(press("Remembered"))?;
        client.settled()?;
        at_every_size(client, "two-rules-listed")
    });
}

/// Every order gives the same: said so, with the switch that ends such
/// questions; and the next one, answered by it.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn an_order_that_makes_no_difference() {
    let cards = [("Soul Warden", 1), ("Essence Warden", 1)];
    e2e::run_with(launch(&cards, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "same")?;
        client.click(press("SkipSame"))?;
        client.settled()?;
        picture(client, "same-spared")?;
        send_and_resolve(client)?;
        play(client, "Ornithopter")?;
        client.wait_for("the switch's answer on the stack", LONG, |s| {
            s.at_rest() && s.at("/view/stack").as_array().is_some_and(|x| x.len() == 2)
        })?;
        ensure!(client.screen()?.control(OPEN).is_none(), "it asked");
        client.screenshot("same-note-full-hd")?;
        Ok(())
    });
}

/// The fourth time the same order is confirmed by hand, the sheet points at
/// the rule that would have spared it.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_rule_is_offered() {
    let hand = "0:Ornithopter;0:Ornithopter;0:Ornithopter;0:Ornithopter;0:Ornithopter";
    e2e::run_with(launch(&TWO, hand), |client| {
        a_duel(client)?;
        for _ in 0..3 {
            ask(client, "Ornithopter")?;
            send_and_resolve(client)?;
        }
        ask(client, "Ornithopter")?;
        picture(client, "offered")
    });
}

/// Poison and a card beside life, in the rows and in the sum.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn poison_and_cards() {
    let cards = [
        ("Swamp", 3),
        ("Soul Warden", 1),
        ("Impact Tremors", 1),
        ("Welcoming Vampire", 1),
    ];
    e2e::run_with(launch(&cards, "0:Ichor Rats;0:Plains"), |client| {
        a_duel(client)?;
        ask(client, "Ichor Rats")?;
        at_every_size(client, "poison")
    });
}

/// One life each: one order wins and the other ends the game for both.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn an_order_that_draws() {
    let cards = [("Swamp", 1), ("Impact Tremors", 1)];
    let launch = launch(&cards, "0:Maggot Carrier;0:Plains").env("BAYLEE_DEV_SEAT_LIFE", "0:1;1:1");
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Maggot Carrier")?;
        client.press("R")?;
        client.settled()?;
        at_every_size(client, "draws")
    });
}

/// An order that loses unless a "you may" is taken: a warning, and Enter
/// left as it is.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn an_order_that_may_lose() {
    let cards = [("Swamp", 1), ("Soul Warden", 1), ("Soul's Attendant", 1)];
    let launch =
        launch(&cards, "0:Maggot Carrier;0:Plains").env("BAYLEE_DEV_SEAT_LIFE", "0:1;1:20");
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Maggot Carrier")?;
        put(client, "Soul's Attendant", 1)?;
        put(client, "Maggot Carrier", 2)?;
        at_every_size(client, "may-lose")
    });
}

/// One with a "may" and one that chooses a target; each with the tooltips of
/// the row above, and a row carried across the others.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn three_with_a_choice() {
    let cards = [
        ("Impact Tremors", 1),
        ("Soul's Attendant", 1),
        ("Warstorm Surge", 1),
    ];
    e2e::run_with(launch(&cards, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "three")?;
        client.hover(press("Way(TargetsFirst)"))?;
        client.wait_until("its name in the head", |s| s.shows("Mit Ziel zuerst"))?;
        client.screenshot("tool-named-full-hd")?;
        client.hover(press("Reach(Always)"))?;
        client.wait_until("its tooltip", |s| !s.at("/tooltip").is_null())?;
        client.screenshot("reach-tooltip-full-hd")?;
        client.press("3")?;
        client.settled()?;
        picture(client, "moved")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn five_twins() {
    let cards = [
        ("Soul Warden", 5),
        ("Impact Tremors", 1),
        ("Corpse Knight", 1),
    ];
    e2e::run_with(launch(&cards, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "twins")
    });
}

const MIXED: [(&str, usize); 12] = [
    ("Soul Warden", 3),
    ("Essence Warden", 2),
    ("Soul's Attendant", 2),
    ("Suture Priest", 1),
    ("Impact Tremors", 3),
    ("Purphoros, God of the Forge", 1),
    ("Corpse Knight", 2),
    ("Terror of the Peaks", 1),
    ("Warstorm Surge", 2),
    ("Witty Roastmaster", 1),
    ("Genesis Chamber", 1),
    ("Ajani's Welcome", 1),
];

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn twenty_mixed() {
    e2e::run_with(launch(&MIXED, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "twenty")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn sixty_of_them() {
    let cards = MIXED.map(|(card, times)| {
        // One of a legend is all the table keeps.
        let legend = card.contains(", ");
        (card, if legend { 1 } else { times * 3 })
    });
    e2e::run_with(launch(&cards, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "sixty")
    });
}

/// A land that hits its player for two and the opponent for one, with two
/// and one life left: one order wins and the other loses.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn an_order_that_wins_and_one_that_loses() {
    let cards = [("Ankh of Mishra", 1), ("Tunneling Geopede", 1)];
    let launch = launch(&cards, FREE).env("BAYLEE_DEV_SEAT_LIFE", "0:2;1:1");
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Plains")?;
        at_every_size(client, "wins")?;
        client.press("R")?;
        client.settled()?;
        at_every_size(client, "loses")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_table_of_four() {
    e2e::run_with(launch(&MIXED[..5], FREE), |client| {
        a_table_of(client, 4)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "four")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_table_of_eight() {
    let lives = "0:40;1:7;2:13;3:22;4:31;5:3;6:38;7:19";
    e2e::run_with(
        launch(&TWO, FREE).env("BAYLEE_DEV_SEAT_LIFE", lives),
        |client| {
            a_table_of(client, 8)?;
            ask(client, "Ornithopter")?;
            at_every_size(client, "eight")
        },
    );
}

const FIVE: [(&str, usize); 4] = [
    ("Impact Tremors", 1),
    ("Soul's Attendant", 1),
    ("Warstorm Surge", 1),
    ("Soul Warden", 2),
];

fn one_look(name: &str, launch: Launch) {
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        picture(client, name)
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_smallest_writing() {
    one_look("smallest", launch(&FIVE, FREE).text_step(TextStep::Xs));
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_largest_writing() {
    one_look("largest", launch(&FIVE, FREE).text_step(TextStep::Xl));
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_english() {
    one_look("english", launch(&FIVE, FREE).lang("en"));
}

/// A language whose words run long.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_french() {
    one_look("french", launch(&FIVE, FREE).lang("fr"));
}

/// The longest names of a reach on the button, in letters of another width.
fn reach_named(lang: &str) {
    e2e::run_with(launch(&FIVE, FREE).lang(lang), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        client.click(press("Reach(Game)"))?;
        client.settled()?;
        at_every_size(client, lang)
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_russian() {
    reach_named("ru");
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_japanese() {
    reach_named("ja");
}

/// A row on the screen: the trigger it stands for, that one's card, and the
/// row's middle and height.
struct Placed {
    label: String,
    card: String,
    x: f32,
    y: f32,
    h: f32,
}

/// The card whose trigger the row of this label stands for. A label is the
/// low half of the handle the view gives.
fn card_of(screen: &Screen, label: &str) -> String {
    screen
        .at("/view/trigger_order")
        .as_array()
        .into_iter()
        .flatten()
        .find(|one| {
            let handle = one["handle"].as_u64().unwrap_or_default();
            (handle & 0xff_ffff).to_string() == label
        })
        .and_then(|one| one["name"].as_str())
        .unwrap_or_default()
        .to_owned()
}

/// The rows as they are drawn, from the top.
#[allow(clippy::cast_possible_truncation)] // places on a screen
fn rows(screen: &Screen) -> Vec<Placed> {
    let number =
        |button: &serde_json::Value, key: &str| button[key].as_f64().map_or(0.0, |n| n as f32);
    let mut rows: Vec<Placed> = screen
        .at("/buttons")
        .as_array()
        .into_iter()
        .flatten()
        .filter(|button| button["kind"] == "browser-card")
        .map(|button| {
            let label = button["label"].as_str().unwrap_or_default().to_owned();
            Placed {
                card: card_of(screen, &label),
                label,
                x: number(button, "at_x"),
                y: number(button, "at_y"),
                h: number(button, "h"),
            }
        })
        .collect();
    rows.sort_by(|a, b| a.y.total_cmp(&b.y));
    rows
}

/// A row on its way: under the pointer, with the others making room and the
/// line where it would land; and the order it leaves behind.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_row_is_carried() {
    let launch = launch(&FIVE, FREE).preference("reduce_motion", false.into());
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        let screen = client.settled()?;
        let places = rows(&screen);
        ensure!(places.len() == 4, "{} rows", places.len());
        let (x, first, third) = (places[0].x, places[0].y, places[2].y);
        client.hold(x, first)?;
        for step in 1..=6_u8 {
            let y = first + (third + 12.0 - first) * f32::from(step) / 6.0;
            client.hover(at(x, y))?;
        }
        std::thread::sleep(Duration::from_millis(500));
        client.screenshot("carried-full-hd")?;
        client.let_go()?;
        std::thread::sleep(Duration::from_millis(80));
        client.screenshot("landing-full-hd")?;
        let after = rows(&client.settled()?);
        ensure!(after[2].label == places[0].label, "it did not land third");
        picture(client, "landed")
    });
}

/// The common case at every size: from the question to the answer it is one
/// key and no wait. What it takes is the machine's, and leaves a player
/// most of two seconds to look.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn the_common_case_is_one_key() {
    let hand = "0:Ornithopter;0:Ornithopter;0:Ornithopter;0:Ornithopter;0:Ornithopter";
    e2e::run_with(launch(&TWO, hand), |client| {
        a_duel(client)?;
        for size in SIZES {
            client.resize(size)?;
            ask(client, "Ornithopter")?;
            let asked = std::time::Instant::now();
            client.press("Enter")?;
            client.wait_for("the triggers on the stack", LONG, |s| {
                s.control(OPEN).is_none()
                    && s.at("/view/stack").as_array().is_some_and(|x| x.len() == 2)
            })?;
            let took = asked.elapsed();
            println!("one key, {}: {took:?}", size.name);
            ensure!(took < Duration::from_secs(1), "{}: {took:?}", size.name);
            resolve(client)?;
        }
        Ok(())
    });
}

/// Three turns as they are played: the order as suggested, one turned
/// around with a rule for the game, and one the rule answers.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn three_turns_with_it() {
    // Enchantments: a creature may be gone by the second turn.
    let cards = [("Impact Tremors", 1), ("Ajani's Welcome", 1)];
    e2e::run_with(launch(&cards, FREE), |client| {
        a_duel(client)?;
        let turn = |client: &Client| client.screen().map(|s| s.at("/view/turn").as_u64());
        ask(client, "Ornithopter")?;
        send_and_resolve(client)?;
        to_my_main_phase_after(client, turn(client)?)?;

        ask(client, "Ornithopter")?;
        client.press("R")?;
        client.press("M")?;
        let screen = client.settled()?;
        ensure!(
            screen.shows("Ganze Partie"),
            "the reach is not on the button"
        );
        let order = on_the_sheet(&screen);
        client.press("Enter")?;
        let screen = client.wait_for("the order on the stack", LONG, |s| {
            s.at_rest() && s.control(OPEN).is_none() && on_the_stack(s).len() == 2
        })?;
        let went = on_the_stack(&screen);
        ensure!(went == order, "{went:?} went, not {order:?}");
        resolve(client)?;
        to_my_main_phase_after(client, turn(client)?)?;

        play(client, "Ornithopter")?;
        let screen = client.wait_for("the rule's answer on the stack", LONG, |s| {
            s.at_rest() && s.at("/view/stack").as_array().is_some_and(|x| x.len() == 2)
        })?;
        ensure!(screen.control(OPEN).is_none(), "it asked");
        let went = on_the_stack(&screen);
        ensure!(went == order, "the rule sent {went:?}, not {order:?}");
        client.screenshot("third-turn")?;
        Ok(())
    });
}

/// Every window the client can be given, the narrow ones too.
const EVERY: [Viewport; 10] = [
    Viewport::PHONE,
    Viewport::COMPACT,
    Viewport::NARROW,
    Viewport::DESKTOP_FLOOR,
    Viewport::new("desk", 1280, 800),
    Viewport::LAPTOP,
    Viewport::FULL_HD,
    Viewport::QHD,
    Viewport::UHD,
    // And small again after the largest.
    Viewport::FULL_HD,
];

/// What the sheet always has to press.
const TOOLS: [&str; 7] = [
    "Keys",
    "Counts",
    "Fold",
    "Reach(Once)",
    "Reach(Suggest)",
    "Reach(Game)",
    "Reach(Always)",
];

/// The box the rows scroll in: of those that scroll, the one with the most
/// rows in it, and the innermost of these. Any row may be scrolled away.
fn list_of(screen: &Screen, places: &[Placed]) -> Option<Rect> {
    screen
        .nodes()
        .iter()
        .filter(|node| node.clip_y == Some(Clip::Scroll) && !node.hidden)
        .map(|node| {
            let held = places.iter().filter(|row| node.rect.holds(row.x, row.y));
            (held.count(), node.rect)
        })
        .filter(|(held, _)| *held > 0)
        .min_by(|(some, a), (other, b)| {
            let area = |rect: &Rect| rect.w * rect.h;
            other.cmp(some).then(area(a).total_cmp(&area(b)))
        })
        .map(|(_, rect)| rect)
}

/// The rows that are seen, each of them whole: one the list cuts is refused.
fn whole_rows<'a>(screen: &Screen, places: &'a [Placed]) -> Result<Vec<&'a Placed>> {
    let list = list_of(screen, places).context("the list")?;
    let mut shown = Vec::new();
    for row in places {
        let (top, bottom) = (row.y - row.h / 2.0, row.y + row.h / 2.0);
        if top >= list.y - 1.0 && bottom <= list.bottom() + 1.0 {
            shown.push(row);
        } else if bottom > list.y + 1.0 && top < list.bottom() - 1.0 {
            bail!("the row at {} is cut by {list}", row.y);
        }
    }
    Ok(shown)
}

/// In every window the sheet stands inside it, its tools over nothing and
/// under nothing, no row is cut, and the pointer carries a row by a place
/// and takes it back.
fn whole_and_in_reach(cards: &[(&str, usize)]) {
    let launch = launch(cards, FREE);
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        for size in EVERY {
            client.resize(size)?;
            point_at_nothing(client)?;
            let screen = client.settled()?;
            let name = size.name;
            let tools: Vec<(&str, Rect)> = TOOLS
                .iter()
                .map(|tool| {
                    let at = screen.locate(&press(*tool));
                    at.map(|at| (*tool, at)).context(name)
                })
                .collect::<Result<_>>()?;
            for (at, (tool, rect)) in tools.iter().enumerate() {
                // What a pointer needs; a finger's are looked at under one.
                ensure!(
                    screen.window().contains(rect, 1.0) && rect.w >= 20.0 && rect.h >= 20.0,
                    "{name}: {tool} is at {rect}"
                );
                for (other, over) in &tools[at + 1..] {
                    let both = rect.overlap(over);
                    ensure!(both.w <= 1.0 || both.h <= 1.0, "{name}: {tool} on {other}");
                }
            }
            let places = rows(&screen);
            let shown = whole_rows(&screen, &places).context(name)?;
            ensure!(shown.len() >= 2, "{name}: {} whole rows", shown.len());
            if size == Viewport::COMPACT || size == Viewport::NARROW {
                client.screenshot(name)?;
            }
            let (x, from, to) = (shown[0].x, shown[0].y, shown[1].y);
            client.hold(x, from)?;
            for step in 1..=4_u8 {
                client.hover(at(x, from + (to + 4.0 - from) * f32::from(step) / 4.0))?;
            }
            client.let_go()?;
            let moved = rows(&client.settled()?);
            ensure!(
                moved[1].label == places[0].label && moved[0].label == places[1].label,
                "{name}: the row did not move by one"
            );
            client.click(press("Undo { again: false }"))?;
            let back = rows(&client.settled()?);
            ensure!(back[0].label == places[0].label, "{name}: not taken back");
        }
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn few_rows_are_whole_and_in_reach_at_every_size() {
    whole_and_in_reach(&TWO);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn many_rows_are_whole_and_in_reach_at_every_size() {
    whole_and_in_reach(&MIXED);
}

/// The row the keyboard is on is seen whole wherever it walks, and the wheel
/// leaves the list on whole rows, at its end too.
fn walked(cards: &[(&str, usize)], sizes: &[Viewport], stride: usize) {
    e2e::run_with(launch(cards, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        for size in sizes {
            client.resize(*size)?;
            point_at_nothing(client)?;
            let mut places = rows(&client.settled()?);
            let count = places.len();
            for (key, presses) in [("ArrowDown", count), ("ArrowUp", count)] {
                for walked in 1..=presses {
                    client.press(key)?;
                    if walked % stride != 0 && walked != presses {
                        continue;
                    }
                    // A key starts the glide. The controls can stand still for
                    // two frames before the list snaps to the next whole row.
                    client.wait_until("the highlighted row fully in view", |s| {
                        let places = rows(s);
                        let aim = s.at("/interaction/aim").to_string();
                        whole_rows(s, &places)
                            .is_ok_and(|shown| shown.iter().any(|row| aim.contains(&row.label)))
                    })?;
                    let screen = client.settled()?;
                    places = rows(&screen);
                    let on = screen.state().pointer("/interaction/aim");
                    let on = on.context("no row has the keyboard")?.to_string();
                    let shown = whole_rows(&screen, &places)
                        .with_context(|| format!("{}: {key} {walked}", size.name))?;
                    ensure!(
                        shown.iter().any(|row| on.contains(&row.label)),
                        "{}: {key} {walked}: {on} is out of sight",
                        size.name
                    );
                }
            }
            let (x, y) = (places[0].x, places[1].y);
            for down in [true, false] {
                client.scroll(at(x, y), if down { 40.0 } else { -40.0 })?;
                let screen = client.settled()?;
                let places = rows(&screen);
                let shown = whole_rows(&screen, &places).context(size.name)?;
                let edge = if down { shown.last() } else { shown.first() };
                let want = if down { places.last() } else { places.first() };
                ensure!(
                    edge.map(|row| &row.label) == want.map(|row| &row.label),
                    "{}: the wheel does not reach the end",
                    size.name
                );
                if down {
                    client.screenshot(&format!("end-{}", size.name))?;
                }
            }
        }
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn the_keyboard_walks_in_sight() {
    let desk = Viewport::new("desk", 1280, 800);
    walked(&FIVE, &[desk, Viewport::COMPACT, Viewport::PHONE], 1);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn the_keyboard_walks_twenty_in_sight() {
    walked(&MIXED, &[Viewport::FULL_HD, Viewport::PHONE], 3);
}

/// A window that shrinks away from under a resting pointer leaves nothing
/// hovered behind.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn nothing_stays_hovered_when_the_window_shrinks() {
    e2e::run_with(launch(&TWO, FREE), |client| {
        a_duel(client)?;
        client.resize(Viewport::UHD)?;
        ask(client, "Ornithopter")?;
        let places = rows(&client.settled()?);
        client.hover(at(places[1].x, places[1].y))?;
        client.wait_until("a row under the pointer", |s| s.hovered().is_some())?;
        client.resize(Viewport::PHONE)?;
        client.wait_until("nothing hovered", |s| s.at_rest() && s.hovered().is_none())?;
        Ok(())
    });
}

/// A carry on film, from the hold to the landing.
fn filmed(still: bool) {
    let launch = launch(&FIVE, FREE)
        .viewport(Viewport::new("desk", 1280, 800))
        .preference("reduce_motion", still.into());
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        let places = rows(&client.settled()?);
        let (x, first, third) = (places[0].x, places[0].y, places[2].y);
        let film = client.start_clip(8000)?;
        client.hold(x, first)?;
        for step in 1..=24_u8 {
            let y = first + (third + 12.0 - first) * f32::from(step) / 24.0;
            client.hover(at(x, y))?;
            std::thread::sleep(Duration::from_millis(60));
        }
        if still {
            client.screenshot("carried-still-desk")?;
        }
        std::thread::sleep(Duration::from_millis(250));
        client.let_go()?;
        client.finish_clip(&film, "carried", || Ok(()))?;
        // At the list's edge it scrolled along, and rests on whole rows.
        let screen = client.settled()?;
        let after = rows(&screen);
        ensure!(after[0].label != places[0].label, "it did not land");
        whole_rows(&screen, &after)?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_carry_on_film() {
    filmed(false);
}

/// The same with nothing gliding.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_carry_held_still() {
    filmed(true);
}

/// Everything a finger may press on the sheet or its bar is 44 points wide
/// and high, inside the window, and on nothing else that is pressed.
///
/// A phone draws them smaller: there a finger reaches beyond the drawing
/// (`ui_button::reach`), up to its neighbour's half of the way.
fn fits_a_finger(client: &Client, tools: &[&str]) -> Result<()> {
    let screen = client.settled()?;
    let phone = screen.window().h < 480.0;
    let least = if phone { 34.5 } else { 43.5 };
    let mut held: Vec<(String, Rect)> = Vec::new();
    for tool in tools {
        let rect = screen.locate(&press(*tool)).context((*tool).to_owned())?;
        held.push(((*tool).to_owned(), rect));
    }
    for (at, (tool, rect)) in held.iter().enumerate() {
        ensure!(
            screen.window().contains(rect, 1.0) && rect.w >= least && rect.h >= least,
            "{tool} is at {rect}"
        );
        for (other, over) in &held[at + 1..] {
            let both = rect.overlap(over);
            ensure!(both.w <= 1.0 || both.h <= 1.0, "{tool} on {other}");
        }
    }
    Ok(())
}

/// What the open sheet has for a finger, whatever it asks.
const TOUCHED: [&str; 7] = [
    "Counts",
    "Fold",
    "Way(Reverse)",
    "Reach(Once)",
    "Reach(Suggest)",
    "Reach(Game)",
    "Reach(Always)",
];

/// A finger on a phone: every target is as large as a finger, and a row is
/// carried by it.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn under_a_finger() {
    let launch = launch(&TWO, FREE).viewport(Viewport::PHONE);
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        point_at_nothing(client)?;
        client.tap(press("Reach(Game)"))?;
        client.wait_until("the rule on the button", |s| {
            s.shows("Bestätigen · Ganze Partie")
        })?;
        // Whatever the window: a tablet has a desk's size and a finger.
        for size in EVERY {
            client.resize(size)?;
            fits_a_finger(client, &TOUCHED).context(size.name)?;
            nothing_is_written_over(&client.settled()?).context(size.name)?;
            if size.name == "desk" {
                client.screenshot("finger-desk")?;
            }
        }
        client.resize(Viewport::PHONE)?;
        fits_a_finger(client, &TOUCHED)?;
        client.screenshot("finger-phone")?;
        nothing_is_written_over(&client.settled()?)?;
        let places = rows(&client.screen()?);
        ensure!(places.len() == 2, "{} rows", places.len());
        let (x, first, second) = (places[0].x, places[0].y, places[1].y);
        client.touch_start(1, x, first)?;
        std::thread::sleep(Duration::from_millis(700));
        for step in 1..=4_u8 {
            let y = first + (second + 8.0 - first) * f32::from(step) / 4.0;
            client.touch_move(1, x, y)?;
        }
        std::thread::sleep(Duration::from_millis(400));
        client.screenshot("finger-carries-phone")?;
        client.touch_end(1, x, second + 8.0)?;
        let after = rows(&client.settled()?);
        ensure!(after[1].label == places[0].label, "it did not land second");
        client.screenshot("finger-dropped-phone")?;
        nothing_is_written_over(&client.settled()?)?;

        // Folded, sent with a rule, answered by it, and the list of them.
        client.tap(press(FOLD))?;
        client.wait_until("the bar", |s| s.control(OPEN).is_none())?;
        fits_a_finger(client, &[FOLD])?;
        client.screenshot("finger-folded-phone")?;
        nothing_is_written_over(&client.settled()?)?;
        client.tap(press(FOLD))?;
        client.wait_until("the sheet again", |s| s.control(OPEN).is_some())?;
        let order = on_the_sheet(&client.settled()?);
        client.tap(press("Confirm"))?;
        client.wait_for("the triggers on the stack", LONG, |s| {
            s.at_rest() && s.control(OPEN).is_none() && on_the_stack(s).len() == 2
        })?;
        resolve(client)?;
        play_by_finger(client, "Ornithopter")?;
        let screen = client.wait_for("the rule's answer on the stack", LONG, |s| {
            s.at_rest() && on_the_stack(s).len() == 2
        })?;
        ensure!(
            on_the_stack(&screen) == order,
            "the rule sent another order"
        );
        client.tap(at(420.0, 230.0))?;
        client.settled()?;
        client.screenshot("finger-note-phone")?;
        client.tap(press("Remembered"))?;
        client.settled()?;
        client.screenshot("finger-remembered-phone")?;
        Ok(())
    });
}

/// The warning under a finger, with both ways out of it large enough.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_losing_order_under_a_finger() {
    let cards = [("Ankh of Mishra", 1), ("Tunneling Geopede", 1)];
    let launch = launch(&cards, FREE)
        .viewport(Viewport::PHONE)
        .env("BAYLEE_DEV_SEAT_LIFE", "0:2;1:1");
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Plains")?;
        point_at_nothing(client)?;
        client.tap(press("Way(Reverse)"))?;
        client.settled()?;
        fits_a_finger(client, &["Counts", "Fold", "Way(Reverse)", "Confirm"])?;
        client.screenshot("finger-loses-phone")?;
        nothing_is_written_over(&client.settled()?)?;
        client.tap(press(FOLD))?;
        client.wait_until("the bar", |s| s.control(OPEN).is_none())?;
        client.settled()?;
        client.screenshot("finger-loses-folded-phone")?;
        nothing_is_written_over(&client.settled()?)?;
        Ok(())
    });
}

/// Twenty triggers under a finger, at the top and at the end of the list.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn twenty_under_a_finger() {
    let launch = launch(&MIXED, FREE).viewport(Viewport::PHONE);
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        point_at_nothing(client)?;
        client.tap(press("Reach(Suggest)"))?;
        fits_a_finger(client, &TOUCHED)?;
        ensure!(
            client.screen()?.shows("Löst zuerst auf"),
            "the direction is not said"
        );
        client.screenshot("finger-twenty-phone")?;
        nothing_is_written_over(&client.settled()?)?;
        let places = rows(&client.settled()?);
        let (x, from) = (places[0].x, places[2].y);
        client.touch_start(1, x, from)?;
        for step in 1..=8_u8 {
            client.touch_move(1, x, from - 14.0 * f32::from(step))?;
        }
        client.touch_end(1, x, from - 112.0)?;
        let screen = client.settled()?;
        ensure!(
            screen.shows("Weiter oben: ") && !screen.shows("Löst zuerst auf"),
            "another row is said to resolve first"
        );
        client.screenshot("finger-twenty-further-phone")?;
        nothing_is_written_over(&client.settled()?)?;
        Ok(())
    });
}
