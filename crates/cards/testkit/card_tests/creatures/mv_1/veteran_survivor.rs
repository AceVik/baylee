//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn veteran_survivor_checks_its_last_tapped_state() {
    survival_after_departure(card_index("cc5b1276-d13e-4392-988d-1315bc90a9b1"));
}
