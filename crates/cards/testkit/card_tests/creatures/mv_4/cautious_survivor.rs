//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn cautious_survivor_checks_its_last_tapped_state() {
    survival_after_departure(card_index("28eb696f-a42c-4444-8139-dfd62029e020"));
}
