//! A free-for-all gets smaller as players leave. Only the seating changes.
//! The view, hand, legal targets and ownership keep their original IDs.

use crate::{Duel, elimination::CHARGE, prefs::Prefs};
use baylee_client_core::layout::{Seat, TableLayout};
use bevy::prelude::*;

pub(crate) fn roster(duel: &Duel) -> Vec<Seat> {
    let Some(view) = &duel.view else {
        return Vec::new();
    };
    let team_of = |player: baylee_core::ids::PlayerId| {
        if let Some(t) = view.archenemy() {
            return Some(if t.boss == player { 1 } else { 2 });
        }
        if duel.emperor().is_some() {
            return Some(1 + player.get() / 3);
        }
        duel.statics
            .as_ref()
            .and_then(|s| s.seats.iter().find(|p| p.player == player))
            .and_then(|s| s.team)
    };
    let mut seats: Vec<_> = std::iter::once(view.seat)
        .chain(view.opponents_in_turn_order())
        .map(|p| Seat::on(p, team_of(p)))
        .collect();
    if seats.len() <= 2 || seats.iter().any(|s| s.team.is_some()) {
        return seats;
    }
    if view.seats.iter().filter(|s| !s.has_lost()).nth(1).is_some() {
        seats.retain(|s| view.seat(s.player).is_some_and(|p| !p.has_lost()));
    } else if let Some(last) = duel.settled_layout().filter(|l| l.slots.len() >= 2) {
        // A result (including simultaneous losses) keeps its last playable
        // geometry. Never add back the players who already left the felt.
        seats.retain(|s| last.slot(s.player).is_some());
    }
    seats
}

/// The destination can still change while the opponents keep playing.
/// Start from the last drawn positions even on two losses in quick succession.
#[derive(Clone, Debug)]
pub struct Regroup {
    pub(crate) from: TableLayout,
    pub(crate) to: TableLayout,
    age: f32,
}

const HOLD: f32 = CHARGE + 0.19;
const SLIDE: f32 = 0.54;

impl Regroup {
    pub(crate) fn progress(&self) -> f32 {
        let t = ((self.age - HOLD) / SLIDE).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }

    fn stage(&self) -> TableLayout {
        if self.age < HOLD {
            return self.from.clone();
        }
        let t = self.progress();
        let mut frame = self.to.clone();
        for slot in &mut frame.slots {
            let Some(old) = self.from.shown(slot.player).filter(|_| !slot.parked) else {
                continue;
            };
            // Move the entire mat as one. Keep the final local mesh dimensions
            // stable, so sync_zones never has to recut a mesh on every tick.
            let reach = slot.reach();
            let start_scale = old.half_extent.x / reach.x.max(0.001);
            slot.scale = start_scale + t * (slot.scale - start_scale);
            slot.half_extent = reach * slot.scale;
            slot.center = old.center.lerp(slot.center, t);
            let delta = slot.facing - old.facing;
            slot.facing = old.facing + delta.sin().atan2(delta.cos()) * t;
        }
        frame
    }
}

pub(crate) fn seat(duel: &mut Duel, layout: TableLayout) {
    if duel.tear.is_some() || duel.free.arranging || duel.replay.is_some() {
        duel.regroup = None;
    } else if let Some(old) = &duel.layout
        && duel
            .settled_layout()
            .is_some_and(|last| last.slots.len() > layout.slots.len())
        && layout.slots.len() >= 2
    {
        duel.regroup = Some(Regroup {
            from: old.clone(),
            to: layout.clone(),
            age: 0.,
        });
    }
    if let Some(change) = &mut duel.regroup {
        change.to = layout;
        duel.layout = Some(change.stage());
    } else {
        duel.layout = Some(layout);
    }
}

pub(super) fn animate(mut duel: ResMut<Duel>, time: Res<Time>, prefs: Option<Res<Prefs>>) {
    if duel.regroup.is_none() {
        return;
    }
    let duel = &mut *duel;
    let Some(change) = &mut duel.regroup else {
        return;
    };
    change.age += time.delta_secs().clamp(0., 0.25);
    if change.age >= HOLD + SLIDE || prefs.is_some_and(|p| p.all().reduce_motion) {
        duel.layout = duel.regroup.take().map(|r| r.to);
    } else if change.age >= HOLD {
        duel.layout = Some(change.stage());
    }
}
