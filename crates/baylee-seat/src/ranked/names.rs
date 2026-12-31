//! The names an account's language model proposes for itself, where Central
//! wants them (baylee-central `central:docs/play/ai-setup.md` §13): asked
//! once, between two rounds, and again after a while where nothing came of
//! it. An administrator chooses.

use super::league::words;
use super::pilot::Pilot;
use super::{Desk, Player};
use baylee_account::ranked::ai::{Request, Response};
use std::time::Duration;
use tokio::task::JoinHandle;
use tokio::time::Instant;

/// How long after an answer that came to nothing the model is asked again.
const AGAIN: Duration = Duration::from_hours(1);

#[derive(Default)]
pub(super) struct Names {
    asking: Option<JoinHandle<anyhow::Result<String>>>,
    asked: Option<Instant>,
}

impl Names {
    pub(super) async fn round(&mut self, player: &Player, pilot: &dyn Pilot, desk: &mut Desk) {
        if let Some(asking) = self.asking.take_if(|asking| asking.is_finished()) {
            match asking.await {
                Ok(Ok(answer)) => propose(player, desk, words::names(&answer)).await,
                Ok(Err(e)) => {
                    tracing::info!(error = %format!("{e:#}"), "the model proposed no name");
                }
                Err(e) => tracing::warn!(error = %e, "the question for names ended"),
            }
        }
        if self.asking.is_some()
            || desk.setup().is_none_or(|setup| !setup.name_wanted)
            || self.asked.is_some_and(|at| at.elapsed() < AGAIN)
            || !pilot.asks()
        {
            return;
        }
        if let Some(answer) = pilot.ask(words::names_question()) {
            self.asked = Some(Instant::now());
            self.asking = Some(tokio::spawn(answer));
        }
    }
}

async fn propose(player: &Player, desk: &mut Desk, names: Vec<String>) {
    if names.is_empty() {
        tracing::info!("the model's answer named nothing");
        return;
    }
    match player
        .call(move |account| account.ai(Request::Names { names }))
        .await
    {
        // The next setup says whether more are wanted.
        Ok(Response::Noted) => desk.ask_again(),
        Ok(_) => tracing::warn!("Central answered the names with something else"),
        Err(e) => tracing::info!(error = %e, "Central did not take the model's names"),
    }
}

impl Drop for Names {
    fn drop(&mut self) {
        if let Some(asking) = &self.asking {
            asking.abort();
        }
    }
}
