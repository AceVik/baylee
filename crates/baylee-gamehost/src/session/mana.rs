//! The Mana-AI at the house's chairs (`baylee_ai::mana`): which permanents
//! pay for the spell the house chose to cast.
//!
//! A host switches it on for a table ([`Session::set_mana_payment`]). What
//! the house casts does not change with it, and neither does a record: a
//! replay applies the recorded answers and asks no house again
//! (`session/resume.rs`).

use super::{SeatKind, Session, SessionRegistry};

impl<D: baylee_engine::engine::LoopDetection, R: SessionRegistry> Session<D, R> {
    /// Seats the Mana-AI beside the planner at every chair the house plays
    /// or comes to play. `payment` says whose payment is played; the other
    /// is computed beside it and the two are compared
    /// ([`Self::mana_counts`]). One engine serves the table's chairs.
    pub fn set_mana_payment(&mut self, payment: baylee_ai::mana::Payment) {
        let format = Some(self.engine.state().format as u8);
        let seat = baylee_ai::mana::ManaSeat::new(payment, format);
        for kind in &mut self.seats {
            if let SeatKind::Ai(agent) | SeatKind::Driven(agent) | SeatKind::StandIn(agent) = kind {
                *agent = agent.clone().with_mana(seat.clone());
            }
        }
        self.mana = Some(seat);
    }

    /// What the Mana-AI and the planner said at this table's house chairs so
    /// far: decisions, disagreements, fallbacks. `None` without a Mana-AI.
    #[must_use]
    pub fn mana_counts(&self) -> Option<baylee_ai::mana::Counts> {
        self.mana
            .as_ref()
            .map(|seat| seat.engine(|engine| *engine.ledger().counts()))
    }
}
