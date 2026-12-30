//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn cynical_loner_checks_its_last_tapped_state() {
    survival_after_departure(card_index("9d5ff568-1c55-4757-94d0-5743ca674bab"));
}
