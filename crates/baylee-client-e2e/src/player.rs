//! A player who finishes a game: answers every question the table asks with
//! the keys a person has, until somebody has won.
//!
//! It plays badly and on purpose simply (it plays what is lit, attacks with
//! everything, blocks with nothing); what it proves is that a whole game can
//! be played to its end from the keyboard, that no question is left without
//! an answer that works, and that the table never stands still. It reads
//! only what `/state` says the client shows, and never the engine.
use crate::{
    client::{Client, Key},
    screen::{Screen, at},
};
use anyhow::{Result, bail};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    time::{Duration, Instant},
};

/// Nothing on the table changed for this long: somebody hangs.
const STILL: Duration = Duration::from_secs(60);
/// A question that so many keys did not answer has no answer here.
const KEYS_FOR_ONE_QUESTION: u32 = 90;
/// Between two readings while another player thinks.
const LOOK: Duration = Duration::from_millis(120);
/// In the zone window plain Enter takes the row under the ring.
const SEND: &str = "Ctrl+Enter";

/// What a game came to.
#[derive(Clone, Debug, Default)]
pub struct Played {
    /// The turn it ended in.
    pub turns: u64,
    /// How often each kind of question was asked of this seat.
    pub asked: BTreeMap<String, u32>,
    /// What the table refused, as `/state.last_error` told it.
    pub refused: BTreeSet<String>,
    /// How many keys it took.
    pub keys: u32,
    /// How long it took.
    pub took: Duration,
}

/// "Skip the turn", as `game.log` writes it.
const SKIP: &str = "Shift+Tab";

/// One question while it stands.
#[derive(Default)]
struct Standing {
    mark: String,
    keys: u32,
    walked: BTreeSet<u64>,
    turn: u64,
    tried: Option<u64>,
    unpaid: BTreeSet<u64>,
}

impl Standing {
    fn begin_question(&mut self, mark: &str, turn: u64) {
        mark.clone_into(&mut self.mark);
        self.keys = 0;
        self.walked.clear();
        if self.turn != turn {
            self.turn = turn;
            self.tried = None;
            self.unpaid.clear();
        }
    }
}

/// The kind of question that stands for this seat (`Priority`,
/// `ChooseTargets`), with what it carries; `None` while nothing is asked.
pub fn question(screen: &Screen) -> Option<(&str, &Value)> {
    match screen.at("/interaction/pending") {
        Value::Object(kinds) => kinds.iter().next().map(|(kind, of)| (kind.as_str(), of)),
        Value::String(kind) => Some((kind, &Value::Null)),
        _ => None,
    }
}

fn count(value: &Value) -> usize {
    value
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0)
}

/// How many things are picked towards the answer so far.
fn picked(screen: &Screen) -> usize {
    count(screen.at("/interaction/selected")) + count(screen.at("/interaction/selected_players"))
}

/// Where to press for a card that no key has taken: the pointer's own way,
/// once the keys had their turn.
fn by_hand(screen: &Screen, kind: &str, of: &Value, keys: u32) -> Option<(f32, f32)> {
    let cards = matches!(kind, "DiscardChoice" | "ChooseCards" | "ChooseTargets");
    if !cards || keys < 54 || !keys.is_multiple_of(9) || picked(screen) > 0 {
        return None;
    }
    let mut shown = screen.cards_in("hand").chain(screen.cards_in("table"));
    let card = shown.find(|card| takes(screen, of, card.object))?;
    Some(card.rect.centre())
}

/// Whether the question takes this card. A discard names no cards: it takes
/// any of the hand.
fn takes(screen: &Screen, of: &Value, card: u64) -> bool {
    match of["options"].as_array() {
        Some(options) => options.iter().any(|id| id.as_u64() == Some(card)),
        None => screen.cards_in("hand").any(|held| held.object == card),
    }
}

/// The way of a person with nothing but a keyboard to a card the question
/// takes: along the row, then the next row, and `E` on the first that fits.
fn walk_to_a_card(screen: &Screen, of: &Value, standing: &mut Standing) -> &'static str {
    if screen.flag("/browser/typing") {
        return "Escape";
    }
    let Some(on) = screen.hovered() else {
        return "D";
    };
    let fits = takes(screen, of, on);
    let new = standing.walked.insert(on);
    if fits && new {
        "E"
    } else if of["options"].is_null() {
        // The hand is the lowest row.
        if fits { "D" } else { "S" }
    } else if new || (fits && standing.keys % 2 == 1) {
        "D"
    } else {
        "S"
    }
}

/// The next key towards an answer.
fn next_key(screen: &Screen, kind: &str, of: &Value, standing: &mut Standing) -> &'static str {
    let turn = standing.keys as usize;
    let open = |field: &str| !screen.at(field).is_null();
    if screen.flag("/browser/put_aside") {
        return "Escape";
    }
    if screen.flag("/browser/open") && screen.flag("/browser/for_choice") {
        // The trigger sheet replaces the zone controls with its own.
        if screen.at("/interaction/pending/Arrange/prompt") == "TriggerOrder" {
            return "Enter";
        }
        let wanted = count(&of["min"]).max(count(&of["count"])).max(1);
        // A search that finds nothing is only looked through.
        if kind == "Arrange" || of["max"] == 0 || picked(screen) >= wanted {
            return SEND;
        }
        // Letters go to the filter. Walk to another row after each pick.
        return if screen.flag("/browser/typing") || turn % 2 == 1 {
            "ArrowDown"
        } else {
            "Enter"
        };
    }
    if screen.at("/pay/open").as_u64().is_some_and(|open| open > 0)
        && (open("/armed") || open("/view/casting"))
    {
        // Choosing X can make a legal cast unaffordable. Cancelling gives
        // priority back at a new sequence number with the very same hand.
        if let Some(card) = standing.tried.take() {
            standing.unpaid.insert(card);
        }
        return "Escape";
    }
    // A cast in progress asks through its own sheets first.
    if open("/armed") || open("/ability_menu") || open("/cast_menu") || open("/mode_sheet") {
        return match turn % 12 {
            9 => "Escape",
            5 => "Space",
            _ => "Enter",
        };
    }
    let cycle = |keys: &[&'static str]| keys[turn % keys.len()];
    match kind {
        "Mulligan" => "K",
        "YesNo" => ["Y", "N"][usize::from(turn % 4 == 3)],
        "Priority" => play_or_pass(screen, of, standing),
        "ChooseAttackers" => {
            let mine = of["attackers"].as_array().map_or(0, Vec::len).min(8);
            let declared = screen
                .at("/interaction/assignments")
                .as_array()
                .map_or(0, Vec::len);
            if turn == 0 {
                "W"
            } else if turn <= 2 * mine && declared < mine {
                ["D", "E"][turn % 2]
            } else if declared > 0 && turn < 4 * mine + 8 {
                "Space"
            } else {
                "O"
            }
        }
        "ChooseBlockers" => cycle(&["O", "O", "W", "E", "Space", "D", "E", "Space", "C"]),
        "DiscardChoice" | "MulliganBottom" | "LegendChoice" | "ChooseCards" | "ChooseTargets" => {
            let wanted = match kind {
                "DiscardChoice" | "MulliganBottom" => count(&of["count"]),
                "LegendChoice" => 1,
                _ => count(&of["min"]).max(1),
            };
            let cards = of["options"].as_array().is_none_or(|o| !o.is_empty());
            if picked(screen) >= wanted {
                // Seldom Enter: on a chosen card under the cursor it takes
                // the choice back.
                if turn % 7 == 6 { "Enter" } else { "Space" }
            } else if !cards {
                // "Target player": no card to stand on, so the aim takes one.
                cycle(&["C", "E"])
            } else if turn < 45 && !screen.flag("/browser/open") {
                walk_to_a_card(screen, of, standing)
            } else if turn > 40 && of["min"] == 0 {
                cycle(&["Space", "N"])
            } else {
                cycle(&["D", "E", "D", "E", "S", "Space", "S", "Space", "Enter"])
            }
        }
        "ChooseNumber" => cycle(&["ArrowUp", "Space", "Enter"]),
        // A letter filters the types by their English names in every language.
        "ChooseSubtype" => cycle(&["G", "Enter", "Backspace"]),
        _ => cycle(&[
            "Enter", "Space", "D", "E", "Space", "S", "Space", "Enter", "ArrowUp", "Enter", "Y",
            "Digit1", "Enter",
        ]),
    }
}

/// Priority: every card of the hand once, while something can be played or is
/// within reach in an own main phase; then the pass.
fn play_or_pass(screen: &Screen, of: &Value, standing: &mut Standing) -> &'static str {
    let hand: BTreeSet<u64> = screen.cards_in("hand").map(|card| card.object).collect();
    let mine = screen.at("/view/active") == screen.at("/view/seat");
    let main = screen
        .at("/view/phase")
        .as_str()
        .is_some_and(|phase| phase.contains("Main"));
    let offered: BTreeSet<_> = ["lands", "castable"]
        .iter()
        .filter_map(|kind| of["legal"][kind].as_array())
        .flatten()
        .filter_map(Value::as_u64)
        .collect();
    if (count(screen.at("/reachable")) == 0 && offered.is_subset(&standing.unpaid))
        || !(mine && main)
        || standing.walked.len() >= hand.len()
        || standing.keys > 60
    {
        // Yield through most opposing turns. Play every fifth one by hand.
        let turn = screen.at("/view/turn").as_u64().unwrap_or(0);
        if !mine && standing.keys == 0 && !turn.is_multiple_of(5) {
            return SKIP;
        }
        // A cost out of reach (an echo, a tax) is paid by no key: say no, and
        // again, since one press only asks.
        return if standing.keys % 6 >= 4 { "N" } else { "Space" };
    }
    match screen.hovered() {
        Some(card) if hand.contains(&card) && standing.walked.insert(card) => {
            if standing.unpaid.contains(&card) {
                return "D";
            }
            standing.tried = Some(card);
            "Enter"
        }
        // The cursor goes with a card that was played: back to the hand.
        Some(card) if !hand.contains(&card) && standing.keys % 2 == 1 => "S",
        _ => "D",
    }
}

/// "Skip the turn", with a controller: held, and not pressed.
const HOLD: &str = "trigger-right, held";

/// The button of a controller for what `key` does. Where the keyboard has a key
/// of its own, *Yes* or *no attack*, a controller goes to the answer that is
/// drawn and presses it.
fn button_for(key: &'static str, screen: &Screen, kind: &str, turn: u32) -> &'static str {
    if screen.flag("/browser/put_aside") || key == "Escape" {
        return "east";
    }
    if screen.flag("/browser/open") && screen.flag("/browser/for_choice") {
        // The ring already stands on the first row even while the caret
        // belongs to the filter. Send only after taking a row.
        return match key {
            SEND => "north",
            "Enter" if kind == "Arrange" => "north",
            "ArrowDown" if turn % 2 == 0 => "south",
            "ArrowDown" => "down",
            _ => "south",
        };
    }
    let zone = screen.at("/hands/zone").as_str();
    // An upkeep cost belongs to the pay row. The focused control there
    // is a menu action, so it has no Yes/No prompt name.
    if screen.control("DeclinePayment").is_some()
        && screen.at("/pay/open").as_u64().is_some_and(|n| n > 0)
    {
        return if zone == Some("answers") {
            "south"
        } else {
            "bumper-right"
        };
    }
    let answer = screen.at("/hands/answer").as_str().unwrap_or_default();
    let to = |wanted: &str| {
        if answer == wanted {
            "south"
        } else if zone == Some("answers") {
            // Along the whole row, and back.
            if (turn / 8) % 2 == 0 { "right" } else { "left" }
        } else {
            "bumper-right"
        }
    };
    let points = matches!(
        kind,
        "Priority"
            | "ChooseAttackers"
            | "DiscardChoice"
            | "MulliganBottom"
            | "LegendChoice"
            | "ChooseCards"
            | "ChooseTargets"
    );
    // The ring begins in the sheet: a block with the first creature there, and
    // none where it cannot.
    if kind == "ChooseBlockers" {
        return match turn {
            0 => "south",
            turn if turn % 5 == 1 => "north",
            _ => to("DeclareNothing"),
        };
    }
    // An attack and a target likewise, and the table's own cards only when the
    // sheet does not do it. With the sheet folded away an attack begins on the
    // first creature that can.
    let begins = zone == Some("over") || zone.is_none() && kind == "ChooseAttackers";
    if matches!(kind, "ChooseAttackers" | "ChooseTargets") && begins && turn < 12 {
        return ["south", "north", "right", "south", "north", "down"][turn as usize % 6];
    }
    // The ring is not where the cards are: back to them first.
    let aside = points && zone.is_some_and(|zone| zone != "tray");
    let taken = match kind {
        "Priority" => screen.at("/armed").is_null() && zone.is_none(),
        _ => zone.is_some() && !points,
    };
    match key {
        SKIP => HOLD,
        "K" => to("Keep"),
        "Y" => to("Yes"),
        "N" => to("No"),
        "O" => to("DeclareNothing"),
        "C" => "view",
        "A" | "D" | "E" | "S" | "W" if aside => "east",
        "A" => "left",
        "D" => "right",
        "S" => "down",
        "W" | "ArrowUp" => "up",
        "E" => "south",
        "Enter" if taken => "south",
        "Space" | "Enter" => "north",
        _ => ["south", "north", "right", "down"][turn as usize % 4],
    }
}

/// What the seat is played with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plays {
    /// The keyboard, and the mouse for a card no key comes to.
    Keyboard,
    /// A controller and nothing else.
    Controller,
}

impl Client {
    /// Plays the seat this client sits in until the game is over, at most
    /// `limit` long. `between` is called with every new question before it is
    /// answered: a test resizes or photographs there.
    ///
    /// Every key goes to `game.log` beside the client's own logs.
    pub fn play_to_the_end(
        &mut self,
        limit: Duration,
        between: impl FnMut(&mut Self, &Screen) -> Result<()>,
    ) -> Result<Played> {
        self.play_with(Plays::Keyboard, limit, between)
    }

    /// The same with what `hands` says.
    pub fn play_with(
        &mut self,
        hands: Plays,
        limit: Duration,
        mut between: impl FnMut(&mut Self, &Screen) -> Result<()>,
    ) -> Result<Played> {
        let began = Instant::now();
        let mut played = Played::default();
        let mut standing = Standing::default();
        let mut log = String::new();
        let mut table = (String::new(), Instant::now());
        let ended = loop {
            let screen = self.screen()?;
            let seconds = began.elapsed().as_secs_f32();
            played.turns = screen
                .at("/view/turn")
                .as_u64()
                .unwrap_or(0)
                .max(played.turns);
            if screen.at("/phase") == "Finished" {
                break Ok(());
            }
            if !screen.in_duel() || screen.at("/phase") == "Closed" {
                break Err(format!("the table closed: phase {}", screen.at("/phase")));
            }
            let error = screen.at("/last_error");
            if !error.is_null() && played.refused.insert(error.to_string()) {
                let _ = writeln!(log, "{seconds:7.1} refused: {error}");
            }
            let place = format!(
                "turn {} {} seq {}",
                screen.at("/view/turn"),
                screen.at("/view/step"),
                screen.at("/view/seq")
            );
            let asked = question(&screen);
            let mark = format!("{place} {}", asked.map_or("-", |(kind, _)| kind));
            if table.0 != mark {
                table = (mark.clone(), Instant::now());
            } else if table.1.elapsed() > STILL {
                break Err(format!(
                    "nothing moved for {STILL:?} at {mark}, awaiting {}",
                    screen.at("/view/awaiting")
                ));
            }
            if began.elapsed() > limit {
                break Err(format!("not over after {limit:?}: {mark}"));
            }
            let Some((kind, of)) = asked else {
                std::thread::sleep(LOOK);
                continue;
            };
            if standing.mark != mark {
                standing.begin_question(&mark, played.turns);
                *played.asked.entry(kind.to_owned()).or_default() += 1;
                between(self, &screen)?;
                if hands == Plays::Controller {
                    self.wait_until("the question hears the controller", |s| {
                        s.flag("/hands/ripe") || s.at("/view/seq") != screen.at("/view/seq")
                    })?;
                    continue;
                }
            }
            if standing.keys >= KEYS_FOR_ONE_QUESTION {
                break Err(format!(
                    "{KEYS_FOR_ONE_QUESTION} keys did not answer {mark}: {of}"
                ));
            }
            if screen.flag("/recall/new") {
                self.wait_until("the answer guard to lift", |s| !s.flag("/recall/new"))?;
                continue;
            }
            if hands == Plays::Keyboard
                && !screen.flag("/browser/for_choice")
                && let Some((x, y)) = by_hand(&screen, kind, of, standing.keys)
            {
                let _ = writeln!(log, "{seconds:7.1} {mark}: a press at {x:.0},{y:.0}");
                standing.keys += 1;
                self.click(at(x, y))?;
                continue;
            }
            let key = next_key(&screen, kind, of, &mut standing);
            let key = match hands {
                Plays::Keyboard => key,
                Plays::Controller => button_for(key, &screen, kind, standing.keys),
            };
            let _ = writeln!(log, "{seconds:7.1} {mark}: {key}{}", pointed_at(&screen));
            standing.keys += 1;
            played.keys += 1;
            self.play_key(hands, key)?;
        };
        played.took = began.elapsed();
        let _ = writeln!(log, "{played:#?}");
        let _ = fs::write(self.dir().join("game.log"), log);
        match ended {
            Ok(()) => Ok(played),
            Err(why) => bail!("{why}\n{played:?}"),
        }
    }

    fn play_key(&self, hands: Plays, key: &'static str) -> Result<()> {
        match (hands, key) {
            (Plays::Controller, HOLD) => {
                self.pad_hold("trigger-right", Duration::from_millis(1700))
            }
            (Plays::Controller, button) => self.pad_press(button),
            (Plays::Keyboard, SKIP) => self.press(Key::named("Tab").shift()),
            (Plays::Keyboard, SEND) => self.send_zone_answer(),
            (Plays::Keyboard, key) => self.press(key),
        }
    }
}

fn pointed_at(screen: &Screen) -> String {
    screen.hovered().map_or_else(String::new, |card| {
        let hand = screen.cards_in("hand").any(|c| c.object == card);
        format!(
            " on {card} {}",
            if hand { "in the hand" } else { "elsewhere" }
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn answer(state: Value, kind: &str) -> (&'static str, &'static str) {
        let of = state["interaction"]["pending"][kind].clone();
        let screen = Screen::new(state, (1366., 768.));
        let key = next_key(&screen, kind, &of, &mut Standing::default());
        (key, button_for(key, &screen, kind, 0))
    }

    #[test]
    fn answer_the_zone_without_writing_in_its_filter() {
        let open = json!({"browser":{"open":true,"for_choice":true,"typing":true}});
        assert_eq!(answer(open.clone(), "ChooseCards"), ("ArrowDown", "south"));
        assert_eq!(answer(open, "Arrange"), (SEND, "north"));
        let search = json!({
            "browser":{"open":true,"for_choice":true,"typing":true},
            "interaction":{"pending":{"ChooseCards":{"min":0}}}
        });
        assert_eq!(answer(search, "ChooseCards"), ("ArrowDown", "south"));
        let nothing = json!({
            "browser":{"open":true,"for_choice":true},
            "interaction":{"pending":{"ChooseCards":{"min":0,"max":0,"options":[]}}}
        });
        assert_eq!(answer(nothing, "ChooseCards"), (SEND, "north"));
        let triggers = json!({
            "browser":{"open":true,"for_choice":true},
            "interaction":{"pending":{"Arrange":{"prompt":"TriggerOrder"}}}
        });
        assert_eq!(answer(triggers, "Arrange"), ("Enter", "north"));
        let aside = json!({"browser":{"put_aside":true}});
        assert_eq!(answer(aside, "ChooseTargets"), ("Escape", "east"));
    }

    #[test]
    fn an_unpaid_x_spell_waits_until_another_turn() {
        let mut standing = Standing::default();
        standing.begin_question("cast", 11);
        standing.tried = Some(15);
        let screen = Screen::new(
            json!({"view":{"casting":{}}, "pay":{"open":1}}),
            (1366., 768.),
        );
        assert_eq!(
            next_key(&screen, "Priority", &Value::Null, &mut standing),
            "Escape"
        );
        standing.begin_question("priority again", 11);
        assert!(standing.unpaid.contains(&15));
        standing.begin_question("another turn", 12);
        assert!(standing.unpaid.is_empty());
    }

    #[test]
    fn cancel_an_unpaid_cast_even_after_the_armed_card_is_gone() {
        let cast = json!({"view":{"casting":{}}, "pay":{"open":1}});
        assert_eq!(answer(cast, "Priority"), ("Escape", "east"));
    }
}
