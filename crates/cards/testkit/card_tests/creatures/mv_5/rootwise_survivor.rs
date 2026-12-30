//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn rootwise_survivor_checks_its_last_tapped_state() {
    survival_after_departure(card_index("e42a6880-7ca6-498d-abc9-fb7ccd08b111"));
}
