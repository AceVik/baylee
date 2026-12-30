//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn acrobatic_cheerleader_checks_its_last_tapped_state() {
    survival_after_departure(card_index("d8ce3f18-26fe-47e8-be8b-0d89d7de7038"));
}
