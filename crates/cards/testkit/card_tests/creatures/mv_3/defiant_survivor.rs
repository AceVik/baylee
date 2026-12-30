//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn defiant_survivor_checks_its_last_tapped_state() {
    survival_after_departure(card_index("7b62c53a-46a2-4c57-9eab-0c6706795b4e"));
}
