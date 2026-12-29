//! A foreground transition is a chance to reattach the *same* seat.
//! Window focus is intentionally irrelevant, including desktop Alt-Tab.
//!
//! Not every absence is announced. A browser freezes a hidden page and a laptop
//! falls asleep without an event, and the next frame is then minutes late
//! ([`Passing::away`]). That is treated as the two edges it was: the socket may
//! be dead without having said so, and what still lies in it is as old as the
//! absence. A fresh one brings the table as it stands, and the player reads
//! meanwhile that the line was lost.

use super::{Duel, DuelPhase, InstalledHost, LinkNote, LinkState, Reconnect};
use crate::passing::Passing;
use bevy::{prelude::*, window::AppLifecycle};

/// Run after the last socket drain and before the retry schedule. Bevy may
/// deliver just Suspended/Running, or both edges in one frame.
pub(super) fn observe(
    mut events: MessageReader<AppLifecycle>,
    host: Option<ResMut<InstalledHost>>,
    phase: Res<State<DuelPhase>>,
    passing: Option<Res<Passing>>,
    mut retry: ResMut<Reconnect>,
    mut duel: ResMut<Duel>,
) {
    let Some(mut host) =
        host.filter(|_| matches!(phase.get(), DuelPhase::Opening | DuelPhase::Playing))
    else {
        if retry.suspended {
            retry.suspended = false;
        }
        events.clear();
        return;
    };
    // A table that is still opening has frames as long as this of its own.
    let unannounced = passing.is_some_and(|passing| passing.away())
        && !retry.suspended
        && *phase.get() == DuelPhase::Playing
        && matches!(host.0.link(), LinkState::Up | LinkState::RankedHold(_));
    let edges = [AppLifecycle::Suspended, AppLifecycle::Running];
    let edges = edges.iter().filter(|_| unannounced);
    for event in edges.chain(events.read()) {
        match event {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended if !retry.suspended => {
                if matches!(
                    host.0.link(),
                    LinkState::Local | LinkState::Refused { .. } | LinkState::Closed(_)
                ) || duel.ending().is_some()
                    || duel.closed.is_some()
                {
                    continue;
                }
                retry.suspended = true;
                host.0.suspend();
                duel.interrupt_answer();
                duel.link_note = Some(match host.0.link() {
                    LinkState::RankedHold(phrase) => LinkNote::just(phrase),
                    _ => baylee_client_core::reconnect::link_note(),
                });
            }
            AppLifecycle::Running if retry.suspended => {
                retry.suspended = false;
                if host.0.link() == LinkState::Down {
                    retry.schedule.wake();
                }
            }
            _ => {}
        }
    }
}

impl Duel {
    /// Keep the last board on screen. An unconfirmed step of a mana plan
    /// or batch cannot tell us whether the server already applied it.
    pub(super) fn interrupt_answer(&mut self) {
        self.outbox.clear();
        self.seat_settings_outbox.clear();
        // What the player had chosen waits for the question to come back.
        // An answer that had left may have arrived or not, so nothing of it
        // is kept: the question asked next may be another.
        self.kept_draft = self
            .interaction
            .take()
            .filter(|i| i.is_mine() && !i.is_sent())
            .or_else(|| self.kept_draft.take());
        self.armed = None;
        self.concede_armed = false;
        self.leave_armed = false;
        self.mana_run = None;
        self.cast_answer = None;
        self.life_answers = None;
        self.settled_deed = None;
        self.cast_menu = None;
        self.ability_menu = None;
        self.ability_tap = None;
        self.mode_ticks = baylee_client_core::modepick::Ticks::default();
        self.granted_menu = baylee_client_core::granted::Draft::default();
        self.pay_staged.clear();
        self.pay_for = None;
        self.pay_first = None;
        self.pay_colours = None;
        self.owed_plan = None;
        self.priority_legal = None;
        self.combat_auto = None;
        self.keep_targets = None;
        self.recall.let_go();
        self.searches.let_go();
        self.trigger_answer = None;
        // The order of triggers is half on its sheet: kept with the draft.
        if !self
            .kept_draft
            .as_ref()
            .is_some_and(baylee_client_core::Interaction::orders_triggers)
        {
            self.trigger_sheet = None;
        }
        self.triggers.lit = crate::triggersheet::Lit::default();
    }
}
