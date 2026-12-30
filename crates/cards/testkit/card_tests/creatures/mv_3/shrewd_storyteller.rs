//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn shrewd_storyteller_checks_its_last_tapped_state() {
    survival_after_departure(card_index("ec238819-81f6-4904-922d-298a17cbac7e"));
}
