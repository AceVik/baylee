//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn reluctant_role_model_checks_its_last_tapped_state() {
    survival_after_departure(card_index("8d24c12a-a300-4199-b2a9-3d5ead8df617"));
}
