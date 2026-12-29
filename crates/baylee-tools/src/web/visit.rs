//! Visits to a served page, step by step: each waits until what it did shows.

use std::time::{Duration, Instant};

use anyhow::{Result, ensure};

use super::drive::Drive;

/// How long one step may take to show an effect.
pub(super) const PATIENCE: Duration = Duration::from_secs(40);

pub(super) struct Visits {
    pub(super) drive: Drive,
    pub(super) began: Instant,
    /// For all of them.
    pub(super) limit: Duration,
}

impl Visits {
    /// Loads the page and waits for its first picture.
    pub(super) fn visit(&mut self) -> Result<()> {
        self.obey(&["go"])?;
        let stage = self.drive.drawn(PATIENCE)?;
        ensure!(stage.starts_with("drawn"), "the page says {stage}");
        self.obey(&["sleep 2"])
    }

    pub(super) fn tell(&self, what: &str) {
        println!("{what} ({:.0} s)", self.began.elapsed().as_secs_f64());
    }

    pub(super) fn obey(&mut self, orders: &[&str]) -> Result<()> {
        for order in orders {
            match order.strip_prefix("press ") {
                Some(place) => {
                    self.drive.order("sleep 1")?;
                    let what = format!("find a control at {place}");
                    self.until(&what, |drive| lies_on(drive, place))?;
                    self.drive.order(&format!("click {place}"))?;
                }
                None => drop(self.drive.order(order)?),
            }
        }
        Ok(())
    }

    pub(super) fn until(
        &mut self,
        what: &str,
        mut done: impl FnMut(&mut Drive) -> Result<bool>,
    ) -> Result<()> {
        self.until_some(what, |drive| Ok(done(drive)?.then_some(())))
    }

    pub(super) fn until_some<T>(
        &mut self,
        what: &str,
        mut found: impl FnMut(&mut Drive) -> Result<Option<T>>,
    ) -> Result<T> {
        let asked = Instant::now();
        loop {
            // A file may go while the store is being read, so an error is
            // believed only when it is still there at the end.
            let why = match found(&mut self.drive) {
                Ok(Some(found)) => return Ok(found),
                Ok(None) => "nothing came of it".to_owned(),
                Err(error) => format!("{error:#}"),
            };
            let waited = asked.elapsed();
            ensure!(
                waited < PATIENCE && self.began.elapsed() < self.limit,
                "could not {what} in {} s: {why}",
                waited.as_secs()
            );
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// Fails on anything the browser's console calls an error and on a file the
    /// build does not hold.
    pub(super) fn is_well(&mut self) -> Result<()> {
        let complaints = self.drive.order("complaints")?;
        ensure!(complaints.is_empty(), "the page complains");
        let missing = self.drive.server().missing();
        ensure!(missing.is_empty(), "missing from the build: {missing:?}");
        Ok(())
    }
}

/// Whether a control or a field lies under the pointer at `place`: the page
/// shows a hand or a text cursor there, once it has drawn a picture with the
/// pointer on it.
pub(super) fn lies_on(drive: &mut Drive, place: &str) -> Result<bool> {
    drive.order(&format!("move {place}"))?;
    drive.order("sleep 0.3")?;
    let cursor = drive.evaluate("document.querySelector('canvas').style.cursor")?;
    Ok(cursor == "pointer" || cursor == "text")
}
