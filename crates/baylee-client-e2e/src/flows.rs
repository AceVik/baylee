//! The ways through the client a player takes again and again, as one call
//! each, so a test spells out only what it is about. Each goes through the
//! interface as a player would (clicks on what is drawn) and returns the
//! screen it arrives at, at rest.
use crate::{
    client::{Client, Key},
    screen::{Screen, Target, at, press},
};
use anyhow::Result;
use std::time::Duration;

/// What only the tables' page has, with or without a connection.
const TABLES: &str = "Play(CreateTable)";
/// The way there from the home, in the windows that show one.
const HOME_PLAY: &str = "Hub(Tab(Tables))";
/// The house on Play's painted table, and the button that starts its game.
const BELL: &str = "Play(House)";
const HOUSE: &str = "Play(PlayHouse)";

impl Client {
    /// Tap the visible head of a card and wait for the hand to rise.
    pub fn open_phone_hand(&self, name: &str) -> Result<()> {
        let screen = self.settled()?;
        // A press target is clipped to the window. Read the whole card
        // to tell whether the hand has risen, even with two copies.
        let card = screen
            .cards_in("hand")
            .find(|c| c.name == name)
            .ok_or_else(|| anyhow::anyhow!("{name} missing from the hand"))?;
        if card.rect.bottom() > screen.window().h + 1.0 {
            self.tap(at(card.rect.centre().0, card.rect.y + 12.0))?;
            self.wait_until("the open hand", |s| {
                s.cards_in("hand")
                    .any(|c| c.object == card.object && c.rect.bottom() <= s.window().h + 1.0)
            })?;
        }
        Ok(())
    }

    /// Expand the phone's question bar when it hides the answer rows.
    pub fn open_phone_answers(&self) -> Result<()> {
        let screen = self.wait_until("the question or its bar", |s| {
            s.control("0").is_some() || s.control("FoldDecision").is_some()
        })?;
        if screen.control("0").is_none() {
            self.tap(press("FoldDecision"))?;
        }
        self.steady_control("0")?;
        Ok(())
    }

    /// Use the device the window has been laid out for.
    pub fn activate(&self, target: Target) -> Result<()> {
        if self.screen()?.at("/hands/layout") == "touch" {
            self.tap(target)
        } else {
            self.click(target)
        }
    }

    /// From the offline tables to the seeded chat's public conversation.
    pub fn open_chat_album(&self) -> Result<()> {
        self.play_offline()?;
        self.devctl()
            .post("seed", &serde_json::json!({"chat_album":true}))?;
        for action in ["Header(Chat)", "GotIt", "Tab(Fixed(Global))"] {
            self.steady_control(action)?;
            self.activate(press(action))?;
        }
        self.settled()?;
        Ok(())
    }

    /// Send the zone window's answer, keeping the suggested order.
    pub fn send_zone_answer(&self) -> Result<()> {
        let enter = Key::named("Enter");
        self.press(if cfg!(target_os = "macos") {
            enter.command()
        } else {
            enter.ctrl()
        })
    }

    /// Stop on arrival so a notice or gift can be answered before navigating.
    pub fn enter_offline_lobby(&self) -> Result<Screen> {
        self.steady_control("Front(PlayOffline)")?;
        self.activate(press("Front(PlayOffline)"))?;
        self.wait_until("the offline lobby", |s| {
            s.flag("/account/offline") && s.at_rest()
        })
    }

    /// From the front door to the offline tables: no account, no gateway.
    pub fn play_offline(&self) -> Result<Screen> {
        self.enter_offline_lobby()?;
        self.open_the_tables()
    }

    /// Presses the first drawn of the controls of `action`, once it is
    /// there. The profile book draws some presses more than once (a deck's
    /// editor: its pencil, its row once it is pointed at and the facing
    /// page), and they all do the same.
    pub fn click_first(&self, action: &str) -> Result<()> {
        self.wait_until(action, |s| s.control(action).is_some())?;
        let screen = self.settled()?;
        let drawn = screen
            .control(action)
            .ok_or_else(|| anyhow::anyhow!("{action} is gone again"))?;
        let (x, y) = drawn.rect.centre();
        self.click(at(x, y))
    }

    /// From the lobby to where a table is opened. A window that shows the
    /// painted home goes through its Play and, without a connection, by the
    /// house's bell; a smaller one has the tables from the start.
    pub fn open_the_tables(&self) -> Result<Screen> {
        let there = |s: &Screen| s.at_rest() && s.control(TABLES).is_some();
        let lobby = self.wait_until("the lobby", |s| {
            there(s) || (s.at_rest() && s.control(HOME_PLAY).is_some())
        })?;
        if there(&lobby) {
            return self.settled();
        }
        if let Some(play) = lobby.control(HOME_PLAY) {
            // Its cards and its plate are two rectangles of one press.
            let (x, y) = play.rect.centre();
            self.activate(at(x, y))?;
        }
        let step = self.wait_until("Play's step", |s| {
            there(s) || (s.at_rest() && s.control(BELL).is_some())
        })?;
        if !there(&step) {
            self.activate(press(BELL))?;
            self.wait_until("the house's page", there)?;
        }
        self.settled()
    }

    /// From the front door to a duel against the house AI (`LocalHost`),
    /// standing at the opening hand's question.
    pub fn play_the_house(&self) -> Result<Screen> {
        self.play_offline()?;
        self.sit_down_with_the_house()
    }

    /// From the offline tables to the same place. On the painted table the
    /// house has a page of its own, behind its bell.
    pub fn sit_down_with_the_house(&self) -> Result<Screen> {
        if self.screen()?.control(BELL).is_some() {
            self.activate(press(BELL))?;
            self.wait_until("the house's page", |s| {
                s.at_rest() && s.control(HOUSE).is_some()
            })?;
        }
        // It waits for the answer that is still out: a deck being saved.
        self.wait_until("the house to be ready", |s| {
            s.control(HOUSE).is_some_and(|house| house.live)
        })?;
        self.activate(press(HOUSE))?;
        self.wait_for(
            "the house game's first view",
            Duration::from_secs(60),
            |s| s.in_duel() && s.at_rest() && s.cards_in("hand").next().is_some(),
        )?;
        self.settled()
    }

    /// From the front door to a local table with one or more house players,
    /// after keeping the opening hand and the camera settling.
    pub fn play_local_table(&self, seats: usize) -> Result<()> {
        self.play_local_table_from(seats, None)
    }

    /// [`Self::play_local_table`] with one of the sheet's starting life
    /// totals (20, 25, 30, 40, 60, 100); a duel keeps its own.
    pub fn play_local_table_from(&self, seats: usize, life: Option<u32>) -> Result<()> {
        anyhow::ensure!((2..=8).contains(&seats), "expected 2 to 8 seats");
        if seats == 2 {
            self.play_the_house()?;
        } else {
            self.play_offline()?;
            self.activate(press("Play(CreateTable)"))?;
            self.activate(press(format!("Play(Players({seats}))")))?;
            if let Some(life) = life {
                self.click(press("Play(Details)"))?;
                self.click(press(format!("Play(LifePreset({life}))")))?;
            }
            self.activate(press("Play(Open)"))?;
            let last = format!("Room(Inspect({}))", seats - 1);
            self.wait_until("all requested chairs", |s| s.control(&last).is_some())?;
            self.activate(press("Room(StartRoom(0))"))?;
            self.wait_for("the opening hand", Duration::from_secs(120), |s| {
                s.in_duel() && s.at_rest() && s.control("Keep").is_some()
            })?;
        }
        self.press("K")?;
        self.wait_for(
            "the table after the opening hand",
            Duration::from_secs(60),
            |s| {
                s.in_duel()
                    && s.control("Keep").is_none()
                    // Ambient motion of flying creatures never stops.
                    && s.at("/phase") == "Playing"
                    && s.at_rest()
                    && s.at("/arrangement/seats").as_u64() == Some(seats as u64)
            },
        )?;
        Ok(())
    }

    /// Open the English game menu and stop before the irreversible click.
    pub fn arm_concession(&self) -> Result<()> {
        self.click(press("ToggleGameMenu"))?;
        self.wait_until("game menu", |s| s.shows("Concede"))?;
        self.settled()?;
        self.click(press("Concede"))?;
        self.wait_until("confirm", |s| s.shows("Concede? Press again"))?;
        self.steady_control("Concede")?;
        Ok(())
    }

    /// Gives the game up and waits for its result. The menu moves down when
    /// a spell opens the stack above it, so a press can meet the place the
    /// button just left; it is made again while the question still stands.
    pub fn concede(&self) -> Result<()> {
        self.arm_concession()?;
        let over = |s: &Screen| s.control("End(Leave)").is_some();
        for _ in 0..3 {
            if self.screen()?.shows("Concede? Press again") {
                self.click(press("Concede"))?;
            }
            if self
                .wait_for("the result", Duration::from_secs(8), over)
                .is_ok()
            {
                return Ok(());
            }
        }
        self.wait_until("the result", over)?;
        Ok(())
    }
}
