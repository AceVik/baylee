//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn house_cartographer_checks_its_last_tapped_state() {
    survival_after_departure(card_index("76d93d50-4fc1-4ed4-a6dc-5fb193286b54"));
}
