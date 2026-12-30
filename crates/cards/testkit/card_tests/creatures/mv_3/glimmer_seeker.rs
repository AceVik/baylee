//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn glimmer_seeker_checks_its_last_tapped_state() {
    survival_after_departure(card_index("cbb5526b-3aa1-43d9-acdb-bd230ce3fe63"));
}
