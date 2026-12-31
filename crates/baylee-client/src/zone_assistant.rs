//! The zone dialog's asks, carried on the account's worker
//! (`docs/client/zones.md` §"The zone dialog").
//!
//! The dialog lives in the table's crate and knows no account
//! ([`crate::zonehelp`]). This tells it what Central offers, sends what it
//! asks for by the one job an account has, and brings back what came. It adds
//! nothing to an ask and reads nothing out of an answer.

use crate::lobby::{LobbyState, assistant::Assist};
use crate::log_assistant::{Sources, transmit};
use crate::zonehelp::{Offered, Outcome, Wish, ZoneHelp};
use crate::{Duel, DuelPhase};
use baylee_client_core::assistant::{Answer, Ask, Task};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

/// The ask the dialog has out, while it has one.
#[derive(Default)]
pub(crate) enum Slot {
    /// None.
    #[default]
    Free,
    /// It runs, or waits to.
    Out(Task),
    /// What came of it.
    Came(Outcome),
}

impl Slot {
    /// Whether an answer, or a word about an ask, is the dialog's.
    pub(crate) const fn waits(&self) -> bool {
        matches!(self, Self::Out(_))
    }

    /// Takes a checked answer that is the dialog's; hands back any other.
    pub(crate) fn take(&mut self, answer: Answer) -> Option<Answer> {
        if !self.waits() {
            return Some(answer);
        }
        *self = Self::Came(match answer {
            Answer::Search(plan) => Outcome::Filter(plan),
            Answer::ZoneHelp(help) => Outcome::Cards(help),
            other => return Some(other),
        });
        None
    }
}

pub(crate) fn install(app: &mut App) {
    app.add_systems(Update, sync.after(crate::log_assistant::sync));
}

/// What Central offers the dialog.
fn offered(assist: &Assist, lang: Lang) -> Offered {
    let ours = assist.zone.waits();
    Offered {
        off: assist.off(Task::Search),
        cards: assist.core.offered(Task::ZoneHelp),
        tiers: assist.tiers().iter().map(|tier| tier.tier).collect(),
        tier: assist.core.tier(),
        via: assist.via(lang).unwrap_or_default(),
        privacy: assist.privacy(lang),
        hold: if assist.core.left().is_some_and(|(left, _)| left == 0) {
            Some(Phrase::AssistExhausted)
        } else {
            (!ours && assist.core.job.is_some()).then_some(Phrase::AssistRunning)
        },
    }
}

fn sync(
    mut state: ResMut<LobbyState>,
    phase: Res<State<DuelPhase>>,
    duel: Option<Res<Duel>>,
    help: Option<ResMut<ZoneHelp>>,
    sources: Sources,
) {
    let Some(mut help) = help else {
        return;
    };
    let open = *phase.get() == DuelPhase::Playing && duel.is_some_and(|it| it.browser.is_open());
    if !open && !help.busy() && matches!(state.assist.zone, Slot::Free) {
        return;
    }
    let state = state.bypass_change_detection();
    if !help.wishes.is_empty() {
        for wish in std::mem::take(&mut help.wishes) {
            match wish {
                Wish::Tier(tier) => state.assist.core.tier = Some(tier),
                Wish::Cancel(task) => {
                    if state.assist.zone.waits() {
                        state.assist.call_off(task);
                    }
                    state.assist.zone = Slot::Free;
                }
                Wish::Ask(ask) => state.assist.zone = ask_central(state, ask, &sources),
            }
        }
    }
    let assist = &mut state.assist;
    if let Slot::Out(task) = assist.zone
        && !assist.core.running(task)
    {
        // It ended without an answer, and left a sentence.
        let why = assist.core.said(task).unwrap_or(Phrase::AssistFailed);
        assist.core.unsay(task);
        assist.zone = Slot::Came(Outcome::Nothing(why));
    }
    if matches!(assist.zone, Slot::Came(_))
        && let Slot::Came(outcome) = std::mem::take(&mut assist.zone)
    {
        help.outcome = Some(outcome);
    }
    let progress = match assist.zone {
        Slot::Out(task) => assist.progress(task),
        _ => None,
    };
    if help.progress != progress {
        help.progress = progress;
    }
    let now = offered(&state.assist, state.lobby.lang());
    if help.offered != now {
        help.offered = now;
    }
}

fn ask_central(state: &mut LobbyState, ask: Ask, sources: &Sources<'_>) -> Slot {
    let task = ask.task();
    let Some(keys) = sources.keys(state) else {
        return Slot::Came(Outcome::Nothing(Phrase::AssistUnavailable));
    };
    match transmit(&mut state.assist, ask, &keys) {
        Ok(()) => Slot::Out(task),
        Err(why) => Slot::Came(Outcome::Nothing(why)),
    }
}

#[cfg(feature = "dev-control")]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;
