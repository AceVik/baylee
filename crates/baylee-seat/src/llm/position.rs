//! A position that comes back within one step: the guard against a loop a
//! model runs that changes nothing.
//!
//! GPT-6.1 Sol cast Arcane Signet and Sol Ring off each other under
//! Tidespout Tyrant for a whole main phase, "to generate mana without
//! spending cards" (game 01a24cd0, 06.12.2026, owner's QA on the build PC): each
//! round left the board, the hands and the pool as they were, and the human
//! across the table passed every window of it. An optional loop is the
//! player's to run (CR 732.2), so the engine does not stop it; a loop that
//! gains something changes the position and is never stopped here.
//!
//! The position is what a player sees of the table at their priority, told
//! without object ids: a card that leaves the battlefield and comes back is
//! a new object (CR 400.7) with a new handle, and a loop's every round
//! would read as new. The second time a position comes back in its step
//! the model is told so and its plan stops; the time after, the seat passes
//! priority for it. A first return is let go.

use baylee_view::{Phase, PlayerView, PublicObject, Step};
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};

/// How often each position was seen in one step.
#[derive(Clone, Debug, Default)]
pub(crate) struct Positions {
    /// The step counted, as its turn, phase and step.
    at: Option<(u32, Phase, Step)>,
    /// Each position's fingerprint and how often it was seen there.
    seen: BTreeMap<u64, u32>,
}

impl Positions {
    /// Counts `view`'s position in its step and returns how often it has
    /// been seen there, this time included. A new step starts the count
    /// again.
    pub(crate) fn count(&mut self, view: &PlayerView) -> u32 {
        let at = (view.turn, view.phase, view.step);
        if self.at != Some(at) {
            self.at = Some(at);
            self.seen.clear();
        }
        let seen = self.seen.entry(fingerprint(view)).or_insert(0);
        *seen = seen.saturating_add(1);
        *seen
    }
}

/// The position in `view`, without any object id: every seat's life,
/// counters, mana pool and the sizes of its hidden zones, the seat's own
/// hand, every public zone, and the stack in its order.
pub(crate) fn fingerprint(view: &PlayerView) -> u64 {
    let mut h = DefaultHasher::new();
    // Whose decision it is: under Mindslaver the seat decides for two
    // players at one table (CR 724.5), and each has a position of their own.
    (
        view.turn,
        view.phase,
        view.step,
        view.active,
        baylee_client_core::decision::resource_player(view),
    )
        .hash(&mut h);
    for seat in &view.seats {
        for held in &seat.named_counters {
            (held.kind, held.count).hash(&mut h);
        }
        (
            seat.player,
            seat.life,
            seat.poison,
            seat.energy,
            seat.rad,
            seat.experience,
            seat.hand_count,
            seat.library_count,
            seat.graveyard_count,
        )
            .hash(&mut h);
        let bearer = seat.ring_bearer.and_then(|id| view.object(id));
        (
            seat.ring_temptations,
            seat.dungeons_completed,
            bearer.map(|bearer| bearer.name.as_str()),
        )
            .hash(&mut h);
        format!("{:?}", seat.mana_pool).hash(&mut h);
    }
    let mut hand: Vec<&str> = view.hand.iter().map(|card| card.name.as_str()).collect();
    hand.sort_unstable();
    hand.hash(&mut h);
    sorted(&view.battlefield).hash(&mut h);
    // The stack's order is part of the position: what resolves first.
    view.stack
        .iter()
        .map(object)
        .collect::<Vec<_>>()
        .hash(&mut h);
    for zone in view
        .graveyards
        .iter()
        .chain(&view.exile)
        .chain(&view.command)
    {
        sorted(zone).hash(&mut h);
    }
    h.finish()
}

/// One public object as the position reads it.
type Object = (
    String,
    u8,
    u8,
    u8,
    Vec<(String, u16)>,
    Option<i16>,
    Option<i16>,
    u16,
    bool,
);

fn object(o: &PublicObject) -> Object {
    let mut counters: Vec<(String, u16)> = o
        .counters
        .iter()
        .map(|c| (format!("{:?}", c.kind), c.count))
        .collect();
    counters.sort_unstable();
    (
        o.name.as_str().to_owned(),
        o.controller.get(),
        o.owner.get(),
        o.status.bits(),
        counters,
        o.power,
        o.toughness,
        o.damage,
        o.attached_to.is_some(),
    )
}

fn sorted(zone: &[PublicObject]) -> Vec<Object> {
    let mut objects: Vec<Object> = zone.iter().map(object).collect();
    objects.sort_unstable();
    objects
}
