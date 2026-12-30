//! Survival after the tapped attacker leaves the battlefield.
use super::{card_index, survival_after_departure};

#[test]
fn kona_rescue_beastie_checks_its_last_tapped_state() {
    survival_after_departure(card_index("76372327-41ec-4516-abff-3b612e073629"));
}
