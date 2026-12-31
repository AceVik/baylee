//! A controller plugged into the client. Buttons are named by place
//! (`docs/client/input.md`): `south`, `east`, `bumper-left`, `down` …
use super::Client;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::{collections::VecDeque, thread::sleep, time::Duration};

impl Client {
    fn pad(&self, body: &serde_json::Value) -> Result<()> {
        self.devctl.post("pad", body)?;
        Ok(())
    }

    /// Plugs in a controller of a maker by its number on the bus, or one that
    /// nobody knows.
    pub fn pad_connect(&self, name: &str, vendor: Option<u16>) -> Result<()> {
        self.pad(&json!({"connect": {"name": name, "vendor": vendor, "product": null}}))
    }

    /// Pulls it out.
    pub fn pad_disconnect(&self) -> Result<()> {
        self.pad(&json!({"disconnect": true}))
    }

    /// Presses a button and lets go of it.
    pub fn pad_press(&self, button: &str) -> Result<()> {
        self.pad(&json!({"press": button}))
    }

    /// Holds a button for this long.
    pub fn pad_hold(&self, button: &str, time: Duration) -> Result<()> {
        self.pad_down(button)?;
        sleep(time);
        self.pad_up(button)
    }

    /// Presses a button and keeps it down.
    pub fn pad_down(&self, button: &str) -> Result<()> {
        self.pad(&json!({"down": button}))
    }

    /// Lets go of a button that is held.
    pub fn pad_up(&self, button: &str) -> Result<()> {
        self.pad(&json!({"up": button}))
    }

    /// Pushes a stick, up and right being positive, until it is pushed
    /// elsewhere.
    pub fn pad_stick(&self, stick: &str, x: f32, y: f32) -> Result<()> {
        self.pad(&json!({"stick": stick, "x": x, "y": y}))
    }

    /// Walks the focus to a control by directions alone, the way a player
    /// would: its name in its screen's focus table, and which one of them.
    pub fn pad_walk(&self, id: &str, item: u64) -> Result<()> {
        const WAYS: [&str; 4] = ["up", "down", "left", "right"];
        for _ in 0..60 {
            let answer = self.devctl.post("pad", &json!({"steps": true}))?;
            let stops = answer["stops"].as_array().context("the steps")?;
            let place = |of: &Value| of.as_u64().and_then(|at| usize::try_from(at).ok());
            let Some(from) = place(&answer["here"]) else {
                self.pad_press("down")?;
                self.settled()?;
                continue;
            };
            let goal = stops
                .iter()
                .position(|stop| stop["id"] == id && stop["item"] == item);
            if goal == Some(from) {
                return Ok(());
            }
            // Breadth first, each place with the first step that led to it.
            let mut first: Vec<Option<usize>> = vec![None; stops.len()];
            let mut line = VecDeque::from([from]);
            while let Some(at) = line.pop_front() {
                for (way, to) in stops[at]["to"].as_array().into_iter().flatten().enumerate() {
                    if let Some(to) = place(to)
                        && to != from
                        && first[to].is_none()
                    {
                        first[to] = Some(first[at].unwrap_or(way));
                        line.push_back(to);
                    }
                }
            }
            let Some(way) = goal.and_then(|goal| first[goal]) else {
                bail!("no way from {} to {id}.{item}: {stops:?}", stops[from]);
            };
            self.pad_press(WAYS[way])?;
            self.settled()?;
        }
        bail!("{id}.{item} was not reached in 60 steps")
    }
}
