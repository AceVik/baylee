//! Whole booster drafts against the house on a real gateway, from the empty
//! door to the final table.
//!
//! These need a local guest stack, named by its port, and are skipped without
//! one (`docs/dev/e2e.md` §"Booster drafts"):
//!
//! ```bash
//! BAYLEE_E2E_STACK_PORT=28776 cargo dev e2e booster_draft
//! ```
use anyhow::Context as _;
use baylee_client_e2e::{prelude::*, stack};
use std::{cell::RefCell, time::Duration};

const PACK: &str = "Draft(Choose(";
const HAND_IN: &str = "Build(SaveDeck)";
/// The basic lands stand first in the builder's list and never run out.
const LAND: &str = "Build(AddFromPool(0, false))";
/// The house answers at once; an engine that has to start takes longer.
const SOON: Duration = Duration::from_mins(1);
/// A round is over when its last match is, and a person at another table may
/// take their time. The house does not play against itself.
const THE_OTHERS: Duration = Duration::from_mins(8);
/// What an answer of the gateway may take. The house takes a card for whoever
/// let a minute go by, so a press that did nothing has to be seen before that.
const AT_ONCE: Duration = Duration::from_secs(10);

/// The cards of the pack on the table, by their controls: the round, the pick
/// and the card.
fn pack(screen: &Screen) -> Vec<&str> {
    let names = screen.controls().iter().map(|c| c.press.as_str());
    names.filter(|name| name.starts_with(PACK)).collect()
}

/// Which pack that is: `1.5`, the fifth pick of the first round.
fn mark(screen: &Screen) -> Option<String> {
    let name = pack(screen).into_iter().next()?;
    let slot = name.strip_prefix(PACK)?.strip_suffix("))")?;
    slot.rsplit_once('.').map(|(pack, _)| pack.to_owned())
}

/// What the lobby calls the way back to a running draft.
fn way_back(screen: &Screen) -> Option<&'static str> {
    let mut words = ["Back to the draft", "Return"].into_iter();
    words.find(|words| screen.shows(words))
}

/// How many cards the player has, as the page counts them.
fn pool(screen: &Screen) -> Option<usize> {
    let mut counts = screen.texts().filter_map(|t| t.strip_prefix("Pool · "));
    counts.next()?.parse().ok()
}

/// The page once its controls hold still. A draft's clock runs in its text
/// and its bar, so `Client::settled`, which compares every node, would wait
/// for good.
fn laid_out(client: &Client) -> Result<Screen> {
    let last = RefCell::new(Vec::new());
    client.wait_until("the page laid out", |s| {
        let before = last.replace(s.controls().to_vec());
        s.at_rest() && before == s.controls()
    })
}

/// The round that waits for the player to sit down.
fn play(screen: &Screen) -> Option<&str> {
    let mut names = screen.controls().iter().map(|c| c.press.as_str());
    names.find(|name| name.starts_with("Draft(Play("))
}

/// Opens a draft of the newest set for `seats` and has the house fill it.
fn open_a_draft(client: &mut Client, seats: usize) -> Result<()> {
    // Beside the painted home the door stands with all the tables.
    if laid_out(client)?.control("Draft(Open)").is_none() {
        client.click(press("Play(AllTables)"))?;
        client.wait_until("the draft's door", |s| {
            s.at_rest() && s.control("Draft(Open)").is_some()
        })?;
    }
    client.click(press("Draft(Open)"))?;
    client.wait_for("the sets of this gateway", SOON, |s| {
        s.control("Draft(Create)").is_some()
    })?;
    laid_out(client)?;
    client.screenshot("door")?;
    let chairs = format!("Draft(Seats({seats}))");
    if client.screen()?.control(&chairs).is_some() {
        client.click(press(chairs))?;
    }
    client.click(press("Draft(Create)"))?;
    client.wait_for("the waiting draft", SOON, |s| {
        s.control("Draft(Start)").is_some()
    })?;
    laid_out(client)?;
    client.screenshot("pod")?;
    client.click(press("Draft(Start)"))?;
    client.wait_for("the first pack", SOON, |s| !pack(s).is_empty())?;
    Ok(())
}

/// Takes a card out of every pack, by the pointer and by the keyboard in
/// turn, until the deck is to be built. `between` sees each new pack first
/// and may take its time: the house picks on for who is away.
fn draft(
    client: &mut Client,
    mut between: impl FnMut(&mut Client, &str) -> Result<()>,
) -> Result<usize> {
    let mut picks = 0;
    let mut last = None;
    loop {
        let screen = client.wait_for("the next pack or the builder", SOON, |s| {
            s.control(HAND_IN).is_some() || mark(s).is_some_and(|now| last.as_ref() != Some(&now))
        })?;
        let Some(now) = mark(&screen) else {
            return Ok(picks);
        };
        between(client, &now)?;
        let screen = client.screen()?;
        let now = mark(&screen).context("the pack is gone")?;
        picks = pool(&screen).context("no count of the pool")?;
        if picks % 2 == 0 {
            let card = pack(&screen)[picks % pack(&screen).len()].to_owned();
            client.click(press(card))?;
            client.wait_until("the button is ready", |s| {
                s.control("Draft(Confirm)").is_some()
            })?;
            client.click(press("Draft(Confirm)"))?;
        } else {
            // Enter chooses the card the ring stands on, and takes it.
            client.press("Enter")?;
            client.press("Enter")?;
        }
        picks += 1;
        client
            .wait_for("the card in the pool", AT_ONCE, |s| {
                s.control(HAND_IN).is_some() || pool(s) == Some(picks)
            })
            .with_context(|| format!("pick {now}"))?;
        client.screen()?.expect_not_shown("Picked for you")?;
        last = Some(now);
        ensure!(picks < 100, "the draft goes on after {picks} picks");
    }
}

/// Hands the deck in, which asks once.
fn hand_in(client: &mut Client) -> Result<()> {
    client.click(press(HAND_IN))?;
    client.wait_until("it asks once", |s| {
        s.control("Shared(ConfirmDestructive)").is_some()
    })?;
    client.screenshot("ready")?;
    client.click(press("Shared(ConfirmDestructive)"))?;
    client.wait_for("the rounds", SOON, |s| play(s).is_some())?;
    laid_out(client)?;
    client.screenshot("rounds")?;
    Ok(())
}

/// Sits down in every round: the first match is played to its end, the others
/// are conceded. Ends at the final table.
fn matches(client: &mut Client, rounds: usize, mut to_the_end: bool) -> Result<()> {
    let mut stuck = None;
    for round in 1..=rounds {
        // This round's own: the last one's button may stand for a moment yet.
        let sit = format!("Draft(Play({round}))");
        client
            .wait_for("the next match", THE_OTHERS, |s| s.control(&sit).is_some())
            .with_context(|| format!("round {round} of {rounds}"))?;
        client.click(press(sit))?;
        client.wait_for("the opening hand", SOON * 2, |s| {
            s.in_duel() && s.at_rest() && s.control("Keep").is_some()
        })?;
        if std::mem::take(&mut to_the_end) {
            client.screenshot("match")?;
            match client.play_to_the_end(Duration::from_mins(15), |_, _| Ok(())) {
                Ok(played) => eprintln!("{played:?}"),
                // The other rounds are played all the same, and the test
                // fails at its end.
                Err(why) => {
                    eprintln!("the first match got stuck: {why}");
                    client.screenshot("stuck")?;
                    stuck = Some(why);
                    client.press("Escape")?;
                    client.concede()?;
                }
            }
        } else {
            client.press("K")?;
            client.wait_until("the hand kept", |s| s.control("Keep").is_none())?;
            client.concede()?;
        }
        client.wait_for("the result", SOON, |s| s.control("End(Leave)").is_some())?;
        // The verdict settles over the last blow for a moment after its
        // controls are there, and a press before it has is not taken.
        std::thread::sleep(Duration::from_secs(4));
        laid_out(client)?;
        client.click(press("End(Leave)"))?;
        client.wait_for("back at the draft", SOON, |s| {
            // The last view of the game stays with a table that is closed.
            s.at("/phase") == "Closed"
                && (play(s).is_some() || s.shows("Round") || s.shows("Results"))
        })?;
        laid_out(client)?;
        client.screenshot(&format!("after-round-{round}"))?;
    }
    client.wait_for("the final table", THE_OTHERS, |s| {
        s.control("Draft(Save)").is_some() && play(s).is_none()
    })?;
    client.wait_for("every result in the final table", AT_ONCE, |s| {
        !s.texts().any(|text| text.starts_with("vs "))
    })?;
    laid_out(client)?;
    client.screenshot("final")?;
    home_again(client)?;
    stuck.map_or(Ok(()), Err)
}

/// From the final table back to the lobby, where nothing waits any more.
fn home_again(client: &mut Client) -> Result<()> {
    const LEAVE: &str = "Draft(Ask(Leave))";
    const SURE: &str = "Shared(ConfirmDestructive)";
    client.click(press(LEAVE))?;
    let asked = client.wait_for("the draft left behind", SOON, |s| {
        s.control(SURE).is_some() || s.control(LEAVE).is_none()
    })?;
    if asked.control(SURE).is_some() {
        client.click(press(SURE))?;
        client.wait_for("the draft left behind", SOON, |s| {
            s.control(LEAVE).is_none() && s.control(SURE).is_none()
        })?;
    }
    laid_out(client)?;
    client.screenshot("left")?;
    client.click(press("Header(Nav(0))"))?;
    let home = client.wait_for("the lobby", SOON, |s| {
        s.at_rest()
            && (s.control("Hub(Tab(Tables))").is_some() || s.control("Play(CreateTable)").is_some())
    })?;
    client.screenshot("home")?;
    ensure!(
        way_back(&home).is_none(),
        "the lobby still calls back to a draft that is over"
    );
    Ok(())
}

/// Eight chairs, three packs, one deck and all seven rounds.
#[test]
#[ignore = "opens a client window and needs a local stack: cargo dev e2e"]
fn a_booster_draft_is_played_from_the_door_to_the_final_table() {
    let Some(port) = stack::port() else { return };
    let launch = stack::launch(&format!("http://127.0.0.1:{port}"));
    e2e::run_with(launch, |client| {
        client.enter_as_a_guest("Arven")?;
        open_a_draft(client, 8)?;
        let picks = draft(client, |client, now| {
            if ["1.1", "1.8", "2.1", "3.5"].contains(&now) {
                laid_out(client)?;
                client.screenshot(&format!("pack-{now}"))?;
            }
            Ok(())
        })?;
        eprintln!("{picks} picks");
        laid_out(client)?;
        client.screenshot("builder")?;
        // One of the lands goes in, and the count of the lands follows.
        client.click(press(LAND))?;
        client.wait_for("one card more", AT_ONCE, |s| s.shows("= 41 / 40"))?;
        client.click(press("Draft(SuggestLands)"))?;
        laid_out(client)?;
        client.screenshot("builder-lands")?;
        hand_in(client)?;
        matches(client, 7, true)
    });
}

/// The client is closed in the middle of a pack, and again in the middle of
/// building, and finds both as they were.
#[test]
#[ignore = "opens a client window and needs a local stack: cargo dev e2e"]
fn a_reopened_client_finds_its_booster_draft_again() {
    let Some(port) = stack::port() else { return };
    let launch = stack::launch(&format!("http://127.0.0.1:{port}"));
    let come_back = |client: &mut Client, name: &str| -> Result<()> {
        client.restart(&launch)?;
        client.enter_as_the_kept_guest()?;
        // The painted home says it on its beam, a smaller window in the bar
        // under the header; the way is told by its words.
        client.wait_for("the way back", SOON, |s| {
            s.at_rest() && way_back(s).is_some()
        })?;
        laid_out(client)?;
        client.screenshot(&format!("{name}-lobby"))?;
        let words = way_back(&client.screen()?).context("the way back is gone")?;
        client.click(label(words))?;
        client.wait_for("the draft", SOON, |s| {
            !pack(s).is_empty() || s.control(HAND_IN).is_some()
        })?;
        laid_out(client)?;
        client.screenshot(name)?;
        Ok(())
    };
    e2e::run_with(launch.clone(), |client| {
        client.enter_as_a_guest("Arven")?;
        open_a_draft(client, 4)?;
        draft(client, |client, now| {
            if now != "2.3" {
                return Ok(());
            }
            // The round, the cards in the pack and those in the pool.
            let count = |s: &Screen| {
                let round = mark(s).and_then(|m| Some(m.split_once('.')?.0.to_owned()));
                (round, pack(s).len(), pool(s).unwrap_or_default())
            };
            let before = count(&laid_out(client)?);
            come_back(client, "reopened-pack")?;
            let after = count(&client.screen()?);
            // The clock ran on, and the house picked when it ran out: every
            // card that is gone from the pack is in the pool.
            ensure!(
                after.0 == before.0
                    && after.1 <= before.1
                    && after.1 + after.2 == before.1 + before.2,
                "round, pack and pool: {before:?} before, {after:?} after"
            );
            Ok(())
        })?;
        laid_out(client)?;
        // The house suggests forty; two lands more make the deck the player's.
        for cards in [41, 42] {
            client.click(press(LAND))?;
            let count = format!("= {cards} / 40");
            client.wait_for("one card more", AT_ONCE, |s| s.shows(&count))?;
        }
        client.screenshot("building")?;
        come_back(client, "reopened-builder")?;
        client.screen()?.expect_shows("= 42 / 40")?;
        hand_in(client)?;
        matches(client, 3, false)
    });
}
