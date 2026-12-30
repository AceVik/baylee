//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn savior_of_the_small_checks_its_last_tapped_state() {
    survival_after_departure(card_index("15f2085f-d5e6-4bc6-870f-00fcaccd981b"));
}
