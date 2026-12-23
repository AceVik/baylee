//! The ways through the client a player takes again and again, as one call
//! each, so a test spells out only what it is about. Each goes through the
//! interface as a player would (clicks on what is drawn) and returns the
//! screen it arrives at, at rest.
use crate::{
    client::Client,
    screen::{Screen, press, text},
};
use anyhow::Result;
use std::time::Duration;

impl Client {
    /// From the front door to the offline lobby: no account, no gateway.
    pub fn play_offline(&self) -> Result<Screen> {
        self.click(press("Front(PlayOffline)"))?;
        self.wait_until("the offline lobby", |s| {
            s.flag("/account/offline") && s.control("Play(PlayHouse)").is_some()
        })?;
        self.settled()
    }

    /// From the front door to a duel against the house AI (`LocalHost`),
    /// standing at the opening hand's question.
    pub fn play_the_house(&self) -> Result<Screen> {
        self.play_offline()?;
        self.sit_down_with_the_house()
    }

    /// From the offline lobby to the same place.
    pub fn sit_down_with_the_house(&self) -> Result<Screen> {
        self.click(press("Play(PlayHouse)"))?;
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
            self.click(press("Play(CreateTable)"))?;
            self.click(press(format!("Play(Players({seats}))")))?;
            if let Some(life) = life {
                self.click(press(format!("Play(LifePreset({life}))")))?;
            }
            self.click(press("Play(Open)"))?;
            let last = format!("Room(Inspect({}))", seats - 1);
            self.wait_until("all requested chairs", |s| s.control(&last).is_some())?;
            self.click(press("Room(StartRoom(0))"))?;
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
        self.click(text("\u{f0c9}"))?;
        self.wait_until("game menu", |s| s.shows("Concede"))?;
        self.settled()?;
        self.click(text("Concede"))?;
        self.wait_until("confirm", |s| s.shows("Concede? Press again"))?;
        Ok(())
    }
}
