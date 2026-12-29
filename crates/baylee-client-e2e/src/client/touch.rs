//! One contact sample per frame, in logical window pixels. No mouse move or
//! forced input-class override is involved in the gesture.
use super::{Client, Target};
use anyhow::Result;
use serde_json::json;

impl Client {
    fn touch(&self, phase: &str, id: u64, x: f32, y: f32) -> Result<()> {
        self.devctl
            .post("touch", &json!({"phase": phase, "id": id, "x": x, "y": y}))?;
        Ok(())
    }

    /// Taps the visible centre of a target using contact 1, down in one frame
    /// and up in the next: a slow machine makes no hold of it.
    pub fn tap(&self, target: impl Into<Target>) -> Result<()> {
        let (screen, rect) = self.reach(&target.into())?;
        let (x, y) = rect.centre();
        screen.refuse_a_real_gateway(x, y)?;
        self.touch("tap", 1, x, y)
    }

    /// Puts one finger down at logical window coordinates. Keep the same
    /// id until the finger lifts. Multiple ids may be down together.
    pub fn touch_start(&self, id: u64, x: f32, y: f32) -> Result<()> {
        self.screen()?.refuse_a_real_gateway(x, y)?;
        self.touch("start", id, x, y)
    }

    /// Moves a pressed finger to an absolute position.
    pub fn touch_move(&self, id: u64, x: f32, y: f32) -> Result<()> {
        self.touch("move", id, x, y)
    }

    /// Lifts a finger, checking the same live gateway guard as a click.
    pub fn touch_end(&self, id: u64, x: f32, y: f32) -> Result<()> {
        self.screen()
            .and_then(|screen| screen.refuse_a_real_gateway(x, y))
            .and_then(|()| self.touch("end", id, x, y))
            .inspect_err(|_| {
                let _ = self.touch_cancel(id, x, y);
            })
    }

    /// Ends a contact without a release or click, as on a system interrupt.
    pub fn touch_cancel(&self, id: u64, x: f32, y: f32) -> Result<()> {
        self.touch("cancel", id, x, y)
    }
}
